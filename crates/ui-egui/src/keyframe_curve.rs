//! The keyframe ease curve editor: a craft Dialog over one or more segments between keyframes, with
//! the two Bezier handles drawn on a time/value graph and the 14 built-in ease presets beside it.
//!
//! Opened from Effect Controls' keyframe context menu ("Ease Curve…"). It edits a [`CurveDraft`]
//! and writes `effects.setKeyframeCurve` on Apply so the edit is a single undo step. The handles
//! are the same four numbers CSS `cubic-bezier()` takes: `y` may leave 0..1 (overshoot).
//!
//! Automation ids: `kfcurve`, `kfcurve.handle.out`, `kfcurve.handle.in`, `kfcurve.preset.<id>`,
//! `kfcurve.apply`, `kfcurve.cancel`.

use craft::ui::buttons::ToggleButton;
use craft::ui::contract::{Bind, Props as _, Show as _, ShowContainer as _};
use craft::ui::dialog::{Dialog, DialogResult};
use craft::ui::display::{Shade, Text};
use craft::ui::sections::{DialogRole, FooterButton};
use egui::{Pos2, Rect, Stroke, Vec2};
use filmcraft_project::{EASE_PRESETS, EasePreset, Interpolation, Keyframe};
use serde_json::json;

use crate::{FilmcraftApp, state::KeyframeRef};

/// What the dialog is editing: a primary segment, optional extra selected segments on the same
/// parameter (applied together on Apply), and the two handles as they stand.
#[derive(Clone, Debug)]
pub struct CurveDraft {
    pub clip: u64,
    pub effect: usize,
    pub param: String,
    pub mask: Option<usize>,
    /// Media time of the keyframe the primary segment starts at, and the one it ends at.
    pub from: i64,
    pub to: i64,
    /// Additional adjacent segments on the same parameter when multiple keyframes are selected.
    pub extra_segments: Vec<(i64, i64)>,
    /// The segment's control points in normalized (time, value) space.
    pub out: [f64; 2],
    pub into: [f64; 2],
    /// Which handle a drag is moving: 0 = out, 1 = in.
    pub dragging: Option<u8>,
    /// Where inside the handle the pointer pressed, so a drag moves the handle by the pointer's
    /// delta instead of snapping its centre onto the cursor.
    pub grab_offset: Vec2,
}

impl CurveDraft {
    #[allow(clippy::too_many_arguments)]
    pub fn new(clip: u64, effect: usize, param: String, mask: Option<usize>, from: i64, to: i64, out: [f64; 2], into: [f64; 2]) -> Self {
        Self { clip, effect, param, mask, from, to, extra_segments: Vec::new(), out, into, dragging: None, grab_offset: Vec2::ZERO }
    }
}

/// The handles a segment shows before anyone has drawn on it: the flat ones `interp` and the
/// influences describe, so the window opens on the curve the timeline is already playing.
pub fn defaults(start: &Keyframe, end: &Keyframe) -> ([f64; 2], [f64; 2]) {
    let bez = |i: Interpolation| matches!(i, Interpolation::Bezier | Interpolation::AutoBezier | Interpolation::ContinuousBezier);
    let out_on = bez(start.interp) || start.interp == Interpolation::EaseOut;
    let in_on = bez(end.interp) || end.interp == Interpolation::EaseIn || bez(start.interp);
    let out = start.out_curve.unwrap_or(if out_on { [start.out_influence.clamp(0.01, 1.0), 0.0] } else { [1.0 / 3.0, 1.0 / 3.0] });
    let into = end.in_curve.unwrap_or(if in_on { [1.0 - end.in_influence.clamp(0.01, 1.0), 1.0] } else { [2.0 / 3.0, 2.0 / 3.0] });
    (out, into)
}

/// The preset whose handles the draft already is, if any: shown highlighted in the library.
pub fn matching_preset(out: [f64; 2], into: [f64; 2]) -> Option<&'static EasePreset> {
    let close = |a: [f64; 2], b: [f64; 2]| (a[0] - b[0]).abs() < 0.005 && (a[1] - b[1]).abs() < 0.005;
    EASE_PRESETS.iter().find(|p| {
        let (o, i) = p.handles();
        close(o, out) && close(i, into)
    })
}

/// Opens the Ease Curve dialog for `target` (using `[target, next]`, or `[prev, target]` if
/// `target` is the last keyframe on its parameter). When multiple keyframes on the same parameter
/// are selected, all consecutive selected segments are carried in `extra_segments`.
pub fn open_for_keyframe(app: &mut FilmcraftApp, target: &KeyframeRef) -> bool {
    let Some(seq) = app.session.active_sequence() else { return false };
    let Some((_, item)) = seq.find_item(filmcraft_project::ClipId(target.clip)) else { return false };
    let Some(effect) = item.effects.get(target.effect) else { return false };
    let param = match target.mask {
        Some(mask_idx) => effect.masks.get(mask_idx).and_then(|m| match target.param.as_str() {
            "feather" => Some(&m.feather),
            "opacity" => Some(&m.opacity),
            "expansion" => Some(&m.expansion),
            "path" => Some(&m.path),
            _ => None,
        }),
        None => effect.param(&target.param),
    };
    let Some(param) = param else { return false };
    let kfs = &param.keyframes;
    if kfs.len() < 2 {
        app.ui.status = tl!("Add at least two keyframes to edit an ease curve").into();
        return false;
    }
    let Some(pos) = kfs.iter().position(|k| k.time == target.time) else { return false };
    let (start_idx, end_idx) = if pos + 1 < kfs.len() { (pos, pos + 1) } else { (pos - 1, pos) };
    let (start, end) = (&kfs[start_idx], &kfs[end_idx]);
    let (out, into) = defaults(start, end);
    let mut draft = CurveDraft::new(target.clip, target.effect, target.param.clone(), target.mask, start.time.0, end.time.0, out, into);

    // Collect any additional adjacent segments when the user selected multiple keyframes on this param.
    let mut selected_times: Vec<i64> = app
        .ui
        .keyframe_selection
        .iter()
        .filter(|r| r.clip == target.clip && r.effect == target.effect && r.mask == target.mask && r.param == target.param)
        .map(|r| r.time.0)
        .collect();
    selected_times.sort_unstable();
    selected_times.dedup();
    for pair in selected_times.windows(2) {
        let seg = (pair[0], pair[1]);
        if seg != (draft.from, draft.to) && kfs.iter().any(|k| k.time.0 == seg.0) && kfs.iter().any(|k| k.time.0 == seg.1) {
            draft.extra_segments.push(seg);
        }
    }

    app.ui.keyframe_curve = Some(draft);
    true
}

const GRAPH: Vec2 = Vec2::new(300.0, 220.0);
/// The preset column beside the graph: spacious wrap layout so Chinese labels have comfortable breathing room.
const PRESETS_W: f32 = 290.0;
const COL_GAP: f32 = 20.0;
/// A press this close to a handle grabs it.
const HIT_RADIUS: f32 = 14.0;

/// The graph's value range: enough headroom for the overshoot presets (−0.4 and 1.56 are the ends
/// of the library) without flattening an ordinary ease into a straight line.
const Y_LO: f64 = -0.55;
const Y_HI: f64 = 1.65;

fn to_screen(r: Rect, p: [f64; 2]) -> Pos2 {
    let x = r.min.x + (p[0].clamp(0.0, 1.0) as f32) * r.width();
    let y = r.max.y - (((p[1] - Y_LO) / (Y_HI - Y_LO)) as f32) * r.height();
    Pos2::new(x, y)
}

fn from_screen(r: Rect, p: Pos2) -> [f64; 2] {
    let x = ((p.x - r.min.x) / r.width()).clamp(0.0, 1.0) as f64;
    let y = Y_LO + ((r.max.y - p.y) / r.height()) as f64 * (Y_HI - Y_LO);
    [x, y]
}

/// Where a press on a handle sits relative to the handle's centre: a drag moves the handle by the
/// pointer's movement, so it stays under the finger instead of jumping to the cursor.
fn grab(pos: Pos2, handle: Pos2) -> Vec2 {
    pos - handle
}

/// The handle's place after the pointer moved to `pos` with `offset` held: the pointer position
/// shifted back by the grab, clamped to the graph's time and the overshoot value range.
fn dragged(r: Rect, pos: Pos2, offset: Vec2) -> [f64; 2] {
    let v = from_screen(r, pos - offset);
    [v[0].clamp(0.0, 1.0), v[1].clamp(-2.0, 3.0)]
}

/// Draws the Ease Curve dialog when open. Returns false when closed.
pub fn show(app: &mut FilmcraftApp, ui: &mut egui::Ui) -> bool {
    let Some(mut d) = app.ui.keyframe_curve.clone() else { return false };
    let v = ui.visuals().clone();
    let well_bg = v.extreme_bg_color;
    let border_col = v.widgets.noninteractive.bg_stroke.color;
    let accent_col = v.selection.bg_fill;
    let hot_col = v.hyperlink_color;
    let text_col = v.text_color();
    let dim_col = v.weak_text_color();
    let mut open = true;
    let mut elems: Vec<(String, Rect, String)> = Vec::new();

    let shown = Dialog::new(tl!("Ease Curve"))
        .automation_key("kfcurve")
        .opened(Bind::bound(&mut open))
        .buttons([FooterButton::new(tl!("Cancel"), DialogRole::Cancel).key("cancel"), FooterButton::new(tl!("Apply"), DialogRole::Accept).key("apply")])
        .show(ui, |ui, _| {
            // The dialog is content-sized: without a cap the preset row would stretch across the
            // whole viewport and leave the graph in a sea of empty space.
            ui.set_max_width(GRAPH.x + COL_GAP + PRESETS_W);
            // The dialog body runs twice in a pass: a measuring run lays it out in a temporary
            // Ui at the origin, then the real run places it. Pointer positions only line up with
            // the real rect, so the measuring run must not move the handles or register their
            // hit areas.
            let live = !craft::ui::runtime::measure::active(ui.ctx());
            ui.horizontal_top(|ui| {
                ui.vertical(|ui| {
                    ui.set_min_width(GRAPH.x);
                    ui.set_max_width(GRAPH.x);
                    let r = ui.allocate_space(GRAPH).1;
                    let (pointer, pressed, down) = ui.input(|i| (i.pointer.latest_pos(), i.pointer.primary_pressed(), i.pointer.primary_down()));
                    let p = ui.painter_at(r);
                    p.rect_filled(r, 4.0, well_bg);
                    p.rect_stroke(r, 4.0, Stroke::new(1.0, border_col), egui::StrokeKind::Inside);
                    for i in 1..4 {
                        let g = i as f32 / 4.0;
                        let x = r.min.x + g * r.width();
                        p.line_segment([Pos2::new(x, r.min.y), Pos2::new(x, r.max.y)], Stroke::new(1.0, border_col.gamma_multiply(0.45)));
                    }
                    for (val, strong) in [(0.0, true), (0.25, false), (0.5, false), (0.75, false), (1.0, true)] {
                        let y = to_screen(r, [0.0, val]).y;
                        let s = if strong { 1.4 } else { 1.0 };
                        p.line_segment(
                            [Pos2::new(r.min.x, y), Pos2::new(r.max.x, y)],
                            Stroke::new(s, border_col.gamma_multiply(if strong { 0.9 } else { 0.35 })),
                        );
                    }
                    let mut prev = to_screen(r, [0.0, filmcraft_project::keyframe::cubic_bezier_y_for_x(d.out[0], d.out[1], d.into[0], d.into[1], 0.0)]);
                    for i in 1..=64 {
                        let x = i as f64 / 64.0;
                        let y = filmcraft_project::keyframe::cubic_bezier_y_for_x(d.out[0], d.out[1], d.into[0], d.into[1], x);
                        let at = to_screen(r, [x, y]);
                        p.line_segment([prev, at], Stroke::new(2.0, accent_col));
                        prev = at;
                    }
                    let a = Pos2::new(r.min.x, to_screen(r, [0.0, 0.0]).y);
                    let b = Pos2::new(r.max.x, to_screen(r, [1.0, 1.0]).y);
                    let out_at = to_screen(r, d.out);
                    let in_at = to_screen(r, d.into);
                    p.line_segment([a, out_at], Stroke::new(1.0, hot_col.gamma_multiply(0.7)));
                    p.line_segment([b, in_at], Stroke::new(1.0, hot_col.gamma_multiply(0.7)));
                    p.circle_filled(a, 3.0, dim_col);
                    p.circle_filled(b, 3.0, dim_col);
                    let dot = |p: &egui::Painter, c: Pos2, hot: bool| {
                        let col = if hot { hot_col } else { text_col };
                        p.circle_filled(c, 6.0, col);
                        p.circle_stroke(c, 6.0, Stroke::new(1.5, well_bg));
                    };
                    let near = |h: Pos2| pointer.is_some_and(|p| p.distance(h) <= HIT_RADIUS);
                    let hot_out = d.dragging == Some(0) || near(out_at);
                    let hot_in = d.dragging == Some(1) || near(in_at);
                    dot(&p, out_at, hot_out);
                    dot(&p, in_at, hot_in);
                    if live {
                        elems.push(("kfcurve.handle.out".into(), Rect::from_center_size(out_at, Vec2::splat(20.0)), "out".into()));
                        elems.push(("kfcurve.handle.in".into(), Rect::from_center_size(in_at, Vec2::splat(20.0)), "in".into()));
                        if d.dragging.is_some() {
                            ui.ctx().set_cursor_icon(egui::CursorIcon::Grabbing);
                        } else if near(out_at) || near(in_at) {
                            ui.ctx().set_cursor_icon(egui::CursorIcon::Grab);
                        }
                        if pressed && let Some(pos) = pointer && r.contains(pos) {
                            let (d_out, d_in) = (pos.distance(out_at), pos.distance(in_at));
                            if d_out.min(d_in) <= HIT_RADIUS {
                                let (which, at) = if d_out <= d_in { (0, out_at) } else { (1, in_at) };
                                d.dragging = Some(which);
                                d.grab_offset = grab(pos, at);
                            }
                        }
                        match d.dragging {
                            Some(which) if down => {
                                if let Some(pos) = pointer {
                                    let v = dragged(r, pos, d.grab_offset);
                                    if which == 0 {
                                        d.out = v;
                                    } else {
                                        d.into = v;
                                    }
                                }
                            }
                            Some(_) => {
                                d.dragging = None;
                                d.grab_offset = Vec2::ZERO;
                            }
                            None => {}
                        }
                    }
                    ui.add_space(8.0);
                    let ox = format!("{:.2}", d.out[0]);
                    let oy = format!("{:.2}", d.out[1]);
                    let ix = format!("{:.2}", d.into[0]);
                    let iy = format!("{:.2}", d.into[1]);
                    let seg_note = if d.extra_segments.is_empty() {
                        tlf!("Out ({ox}, {oy})   ·   In ({ix}, {iy})", ox = ox, oy = oy, ix = ix, iy = iy)
                    } else {
                        format!(
                            "{}   ·   {}",
                            tlf!("Out ({ox}, {oy})   ·   In ({ix}, {iy})", ox = ox, oy = oy, ix = ix, iy = iy),
                            tlf!("{n} segments", n = d.extra_segments.len() + 1)
                        )
                    };
                    Text::new(seg_note).shade(Shade::Muted).show(ui);
                });
                ui.add_space(COL_GAP);
                ui.vertical(|ui| {
                    ui.set_min_width(PRESETS_W);
                    ui.set_max_width(PRESETS_W);
                    Text::new(tl!("Nonlinear Presets")).show(ui);
                    ui.add_space(8.0);
                    let current = matching_preset(d.out, d.into);
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing = egui::vec2(8.0, 8.0);
                        for preset in EASE_PRESETS.iter() {
                            let sel = current.is_some_and(|c| c.id == preset.id);
                            let out_btn = ToggleButton::new(crate::i18n::t(preset.label), Bind::given(sel))
                                .automation_key(format!("kfcurve.preset.{}", preset.id))
                                .show(ui);
                            if live && out_btn.value().is_some() {
                                let (o, i2) = preset.handles();
                                d.out = o;
                                d.into = i2;
                            }
                        }
                    });
                });
            });
            ui.add_space(12.0);
            Text::new(tl!("Drag the handles: a control point above the top line overshoots")).shade(Shade::Muted).show(ui);
        });

    for (id, r, l) in elems {
        crate::automation::access_region(ui, &id, r, &l);
    }

    if let Some(answer) = shown.output.result(|| ()) {
        if matches!(answer, DialogResult::Ok(())) {
            let segments: Vec<(i64, i64)> = std::iter::once((d.from, d.to)).chain(d.extra_segments.iter().copied()).collect();
            for (idx, (from, to)) in segments.into_iter().enumerate() {
                let mut params = json!({
                    "clip": d.clip,
                    "effect": d.effect,
                    "param": d.param,
                    "from": from,
                    "to": to,
                    "out": [d.out[0], d.out[1]],
                    "in": [d.into[0], d.into[1]],
                    "begin": idx == 0,
                    "merge": idx > 0,
                });
                if let Some(m) = d.mask {
                    params["mask"] = json!(m);
                }
                if let Err(e) = app.session.execute("effects.setKeyframeCurve", params) {
                    app.ui.status = e.to_string();
                    break;
                }
            }
        }
        app.ui.keyframe_curve = None;
        return false;
    }
    if open {
        app.ui.keyframe_curve = Some(d);
        true
    } else {
        app.ui.keyframe_curve = None;
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use filmcraft_time::Tick;

    fn kf(t: i64, interp: Interpolation) -> Keyframe {
        let mut k = Keyframe::new(Tick(t), filmcraft_project::ParamValue::Float(0.0));
        k.interp = interp;
        k
    }

    #[test]
    fn defaults_match_the_shape_the_timeline_plays() {
        let (o, i) = defaults(&kf(0, Interpolation::Linear), &kf(10, Interpolation::Linear));
        assert!((o[0] - 1.0 / 3.0).abs() < 1e-9 && (i[0] - 2.0 / 3.0).abs() < 1e-9);
        let (o, _) = defaults(&kf(0, Interpolation::EaseOut), &kf(10, Interpolation::Linear));
        assert!(o[1].abs() < 1e-9, "a flat handle sits on the value it starts from");
        let mut k = kf(0, Interpolation::Bezier);
        k.out_curve = Some([0.12, 0.9]);
        let (o, _) = defaults(&k, &kf(10, Interpolation::Bezier));
        assert_eq!(o, [0.12, 0.9], "a hand-set handle is what the window opens on");
    }

    #[test]
    fn a_preset_is_found_by_its_handles() {
        let (o, i) = EasePreset::find("backOut").unwrap().handles();
        assert_eq!(matching_preset(o, i).map(|p| p.id), Some("backOut"));
        assert!(matching_preset([0.5, 0.5], [0.5, 0.5]).is_none());
    }

    #[test]
    fn screen_space_round_trips() {
        let r = Rect::from_min_size(Pos2::new(0.0, 0.0), GRAPH);
        for p in [[0.0, 0.0], [1.0, 1.0], [0.33, 1.56], [0.0, -0.4]] {
            let back = from_screen(r, to_screen(r, p));
            assert!((back[0] - p[0]).abs() < 1e-4 && (back[1] - p[1]).abs() < 1e-4, "{p:?} -> {back:?}");
        }
    }

    #[test]
    fn grabbing_a_handle_keeps_its_place_and_dragging_follows_the_pointer() {
        let r = Rect::from_min_size(Pos2::new(10.0, 20.0), GRAPH);
        let handle = to_screen(r, [0.33, 0.33]);
        // A press a few pixels off the centre grabs the handle without moving it.
        let press = handle + Vec2::new(6.0, -4.0);
        let offset = grab(press, handle);
        let held = dragged(r, press, offset);
        assert!((held[0] - 0.33).abs() < 1e-3 && (held[1] - 0.33).abs() < 1e-3, "the handle stays under the press: {held:?}");
        // Moving the pointer 40 px right moves the handle by the same 40 px, whatever the grab offset.
        let moved = dragged(r, press + Vec2::new(40.0, 0.0), offset);
        let dx = to_screen(r, moved).x - handle.x;
        assert!((dx - 40.0).abs() < 1e-3, "the handle follows the pointer one to one, moved by {dx} px");
    }
}
