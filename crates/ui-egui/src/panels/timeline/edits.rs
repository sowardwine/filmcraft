//! The one dispatch for every `TimelineEdit` the Timeline panel reports.
//!
//! Each arm turns an edit into engine commands, so a gesture is one undo step and reproducible over the control
//! channel. Gestures with a running value go through `value_edit::run`, which owns the undo mark. Nothing is stored
//! across passes: a pass applies only the edits it received.

use craft::behavior::{ColumnWidth, EditEvent, SelectionChange};
use craft::timeline::ui::{DragEvent, LineOwner, MarkerEdit, TimelineEdit, TrackSwitch, TransitionEdit, ValueLineEdit};
use craft::timeline::{ClipEdge, ClipEdit, TrimKind};
use filmcraft_project::mixer::LANE_VOLUME;
use filmcraft_project::{ClipId, ItemKind, Sequence, TrackId, TrackKind, TransitionId};
use filmcraft_time::Tick;
use serde_json::{Value, json};

use super::preview::shift_track;
use crate::FilmcraftApp;
use crate::dock::PanelKind;
use crate::panels::mixer::{FADER_RANGE, FADER_SCALE};
use crate::state::Tool;

/// Applies the edits of one pass, in the order the user made them.
pub(crate) fn apply(app: &mut FilmcraftApp, ctx: &egui::Context, edits: Vec<TimelineEdit>) {
    app.tl.preview = app.tl.preview.next(app, &edits);
    // The lanes drew this pass before their gesture edits arrived: the clips follow the pointer from the framework's own
    // gesture, the transitions from the preview just folded. The pass runs again, with no gesture edits, to draw them together.
    if edits.iter().any(|edit| matches!(edit, TimelineEdit::Clip(_) | TimelineEdit::Line { .. })) {
        ctx.request_discard("the timeline preview follows the gesture");
    }
    for edit in &edits {
        apply_one(app, ctx, edit);
    }
}

fn apply_one(app: &mut FilmcraftApp, ctx: &egui::Context, edit: &TimelineEdit) {
    match edit {
        TimelineEdit::Clip(event) => clip(app, ctx, event),
        TimelineEdit::Playhead(event) => playhead(app, event),
        TimelineEdit::WorkArea(event) => work_area(app, event),
        TimelineEdit::MarkerSpan(event) => {
            if let Some(span) = committed(event) {
                let duration = app.session.active_sequence().map_or(0, |seq| seq.settings.frame_rate.frame_at(span.duration));
                exec(app, "markers.edit", json!({"marker": span.id.0, "time": span.start.0, "durationFrames": duration}));
            }
        }
        TimelineEdit::Marker(marker) => match marker {
            MarkerEdit::Pressed(id) => {
                let start = app.session.active_sequence().and_then(|seq| seq.markers.iter().find(|m| m.id.0 == id.0)).map(|m| m.start);
                if let Some(start) = start {
                    app.stop_for_scrub();
                    app.session.set_playhead(start.max(Tick::ZERO));
                }
            }
            MarkerEdit::Open(id) => {
                let found = app.session.active_sequence().and_then(|seq| seq.markers.iter().find(|m| m.id.0 == id.0)).cloned();
                if let Some(found) = found {
                    crate::panels::marker_properties::open(app, ctx, &found);
                }
            }
            MarkerEdit::Delete(id) => exec(app, "markers.delete", json!({"marker": id.0})),
            _ => {}
        },
        TimelineEdit::Switch { track, switch, value, exclusive, .. } => switch_track(app, *track, *switch, *value, *exclusive),
        TimelineEdit::Label { track, label, .. } => {
            // A `MarkerColor` is an index into `Label::ALL`.
            let name = label.and_then(|c| filmcraft_project::Label::ALL.get(c.0 as usize).map(|l| l.name())).unwrap_or("");
            exec(app, "timeline.setTrack", json!({"track": track.0, "label": name}));
        }
        // A cancelled drag goes back to the height the track had before it.
        TimelineEdit::TrackHeight { track, height, from, .. } => {
            let shown = match height {
                DragEvent::Begin(h) | DragEvent::Update(h) | DragEvent::Commit(h) | DragEvent::Set(h) => Some(*h),
                DragEvent::Cancel => Some(*from),
                _ => None,
            };
            if let Some(h) = shown {
                let video = app.session.active_sequence().and_then(|seq| seq.track(TrackId(track.0))).map(|t| t.kind == TrackKind::Video);
                match video {
                    Some(true) => app.ui.timeline.video_track_h = h,
                    Some(false) => app.ui.timeline.audio_track_h = h,
                    None => {}
                }
            }
        }
        TimelineEdit::HeaderWidth(event) => {
            if let Some(ColumnWidth::Fixed(w)) = event.landed() {
                app.ui.timeline.header_w = *w;
            }
        }
        TimelineEdit::Divider(event) => {
            if let Some(share) = event.landed() {
                app.ui.timeline.split = *share;
            }
        }
        TimelineEdit::Select { change, unlinked, .. } => select(app, change, *unlinked),
        TimelineEdit::ContextMenu { .. } | TimelineEdit::RulerMenu { .. } | TimelineEdit::MarkerMenu { .. } => super::menus::request(app, edit),
        TimelineEdit::OpenClip(clip) => open_clip(app, *clip),
        TimelineEdit::MasterVolume(event) => master_volume(app, event),
        TimelineEdit::TrackAction { track, action, .. } => match action.0 {
            "voiceover" | "voiceover.settings" => crate::panels::voiceover::on_action(app, ctx, TrackId(track.0), *action),
            "keyframes" => super::menus::request(app, edit),
            _ => {}
        },
        TimelineEdit::Drop(drop) => super::drops::apply(app, ctx, drop),
        TimelineEdit::Transition(event) => transition(app, event),
        TimelineEdit::SelectTransitions(change) => match change {
            SelectionChange::Set(ids) => exec(app, "timeline.select", json!({"transitions": ids})),
            SelectionChange::Toggle(id) => exec(app, "timeline.select", json!({"transitions": [id], "toggle": true})),
            SelectionChange::Clear => exec(app, "timeline.select", json!({"transitions": []})),
            _ => {}
        },
        TimelineEdit::OpenTransition(id) => crate::panels::transition_controls::open_duration(app, ctx, TransitionId(*id)),
        TimelineEdit::EditPoint { point, add, .. } => {
            let kind = match point.kind {
                TrimKind::Ripple => "ripple",
                TrimKind::Roll => "roll",
                _ => "trim",
            };
            exec(app, "trim.selectEditPoint", json!({"clip": point.clip.0, "edge": edge_name(point.edge), "kind": kind, "add": add}));
        }
        // Empty time with no gap in it (past the last clip) picks nothing, and drops the gap picked before.
        TimelineEdit::Gap { track, at, .. } => {
            if app.session.execute("timeline.selectGap", json!({"track": track.0, "time": at.0})).is_err() {
                exec(app, "edit.deselectAll", json!({}));
            }
        }
        TimelineEdit::Line { owner, edit, .. } => line(app, *owner, edit),
        _ => {}
    }
}

/// Runs one engine command; its error goes to the status line.
fn exec(app: &mut FilmcraftApp, command: &str, params: Value) {
    if let Err(e) = app.session.execute(command, params.clone()) {
        // Name the command and its arguments: a gesture that commits nothing looks like a snap back to the user, so
        // the status bar has to say which call refused and why.
        app.ui.status = format!("{command} {params}: {e}");
    }
}

/// The value a gesture ended with: a commit or a one-step set.
fn committed<T>(event: &EditEvent<T>) -> Option<&T> {
    match event {
        EditEvent::Commit { after, .. } | EditEvent::Set { after, .. } => Some(after),
        _ => None,
    }
}

fn edge_name(edge: ClipEdge) -> &'static str {
    if edge == ClipEdge::In { "in" } else { "out" }
}

/// Whether `id` is a caption of one of the sequence's caption tracks.
fn is_caption(seq: &Sequence, id: u64) -> bool {
    seq.caption_tracks.iter().any(|t| t.captions.iter().any(|c| c.id.0 == id))
}

/// The ids split into clip ids and caption ids.
fn split_captions(seq: Option<&Sequence>, ids: impl IntoIterator<Item = u64>) -> (Vec<u64>, Vec<u64>) {
    ids.into_iter().partition(|id| !seq.is_some_and(|s| is_caption(s, *id)))
}

/// G5: close a tiny sliver gap (<= 50 ms) next to a neighbour edge when snapping is on,
/// without ever pulling a clip back onto its own original start or overlapping another clip.
fn close_the_gap(seq: &Sequence, tid: TrackId, moving: &[u64], orig_start: Tick, at: Tick, duration: Tick, snap: bool) -> Tick {
    const NEAR: f64 = 0.05;
    if !snap {
        return at;
    }
    let Some(track) = seq.track(tid) else { return at };
    let mut best = at;
    let mut best_d = Tick::from_seconds_f64(NEAR);
    let at_end = at + duration;
    let overlaps_other = |start: Tick| {
        let end = start + duration;
        track.items.iter().filter(|o| !moving.contains(&o.id.0)).any(|o| start < o.start + o.duration && end > o.start)
    };
    for other in track.items.iter().filter(|o| !moving.contains(&o.id.0)) {
        for edge in [other.start, other.start + other.duration] {
            for (here, landed) in [(at, edge), (at_end, edge - duration)] {
                let d = if here > edge { here - edge } else { edge - here };
                if d < best_d && landed >= Tick::ZERO && landed != orig_start && !overlaps_other(landed) {
                    best_d = d;
                    best = landed;
                }
            }
        }
    }
    best
}

fn clip(app: &mut FilmcraftApp, _ctx: &egui::Context, event: &EditEvent<ClipEdit>) {
    match event {
        // a running drag is previewed, not applied
        EditEvent::Begin { .. } | EditEvent::Update { .. } | EditEvent::Cancel { .. } => {
            match event {
                EditEvent::Begin { .. } | EditEvent::Cancel { .. } => app.ui.drag_track_delta = 0,
                EditEvent::Update { value: ClipEdit::Move { track_delta, .. }, .. } => {
                    app.ui.drag_track_delta = *track_delta;
                }
                // A trim shows the length it would leave while the edge is still moving, so the drag can be read
                // without letting go; the commit below applies it, over its neighbour.
                EditEvent::Update { value: ClipEdit::Trim { clip, edge, delta, .. }, .. } => {
                    let shown = app.session.active_sequence().and_then(|seq| seq.find_item(filmcraft_project::ClipId(clip.0)).map(|(_, it)| it));
                    if let Some(it) = shown {
                        let after = if matches!(edge, ClipEdge::In) { it.duration - *delta } else { it.duration + *delta };
                        let seconds = after.0 as f64 / 254_016_000_000.0;
                        app.ui.trim_preview = Some(format!("{seconds:.2} s"));
                    }
                }
                _ => {}
            }
            return;
        }
        _ => {}
    }
    let Some(edit) = committed(event) else { return };
    match edit {
        ClipEdit::Move { clips, delta, track_delta, new_track, copy, insert, .. } => {
            // Reset the remembered track delta on commit; use the event's own `track_delta` (which the
            // timeline panel already retargeted continuously via `resolve_move`).
            app.ui.drag_track_delta = 0;
            if *delta == Tick::ZERO && *track_delta == 0 && !*new_track {
                return;
            }
            let (copy, insert) = (*copy, *insert);
            let (moves, captions) = {
                let Some(seq) = app.session.active_sequence() else { return };
                // Only clips of the same track kind as the primary dragged clip change tracks; linked
                // partner streams (e.g. Audio linked to a Video clip dragged up to V2) follow horizontally
                // on their own track without jumping/overwriting other audio tracks (Premiere Pro behaviour).
                let drag_kind = clips.first().and_then(|c| seq.find_item(ClipId(c.0))).and_then(|(tid, _)| seq.track(tid)).map(|t| t.kind);
                let mut seen = std::collections::HashSet::new();
                let mut ids: Vec<u64> = clips.iter().map(|c| c.0).filter(|c| seen.insert(*c)).collect();
                // Dragging a clip that is part of the selection carries the selection with it, captions
                // included: the bars move as one block, as they appear selected. Dragging an unselected clip
                // still moves only that clip (#srt-follow).
                let dragging_selected =
                    ids.iter().any(|c| app.session.state.selection.iter().any(|s| s.0 == *c) || app.session.state.caption_selection.iter().any(|s| s.0 == *c));
                if dragging_selected && !copy && !insert {
                    for c in app.session.state.selection.iter().chain(app.session.state.caption_selection.iter()) {
                        if seen.insert(c.0) {
                            ids.push(c.0);
                        }
                    }
                }
                let (clip_ids, mut caption_ids) = split_captions(Some(seq), ids);
                if matches!(app.ui.tool, Tool::TrackSelectForward | Tool::TrackSelectBackward) && !copy && !insert {
                    for c in &app.session.state.caption_selection {
                        if !caption_ids.contains(&c.0) {
                            caption_ids.push(c.0);
                        }
                    }
                }
                // A drop that ends where the clip already sat must not reach the engine: `timeline.move` to the same
                // start still pushes an undo entry, which is why a bounced drag filled the History with empty moves.
                let snap_now = app.session.state.snapping;
                let moves: Vec<Value> = clip_ids
                    .iter()
                    .filter_map(|c| {
                        let (tid, it) = seq.find_item(ClipId(*c))?;
                        let same_kind = drag_kind.is_none_or(|k| seq.track(tid).is_some_and(|t| t.kind == k));
                        let eff_delta = if same_kind { *track_delta } else { 0 };
                        let eff_new = *new_track && same_kind;
                        let dest_tid = shift_track(seq, tid, eff_delta).unwrap_or(tid);
                        let to = if eff_new { json!("new") } else { json!(dest_tid.0) };
                        // G5: a drop that lands a sliver away from a neighbour's edge closes the gap without
                        // overlapping neighbours or snapping back to its own start.
                        let at = if eff_new {
                            (it.start + *delta).max(Tick::ZERO)
                        } else {
                            close_the_gap(seq, dest_tid, &clip_ids, it.start, (it.start + *delta).max(Tick::ZERO), it.duration, snap_now)
                        };
                        if at == it.start && dest_tid == tid && !eff_new {
                            return None;
                        }
                        Some(json!({"clip": c, "track": to, "time": at.0}))
                    })
                    .collect();
                (moves, caption_ids)
            };
            let copying = copy;
            if moves.is_empty() {
                if !captions.is_empty() {
                    let command = if copying { "captions.duplicate" } else { "captions.move" };
                    exec(app, command, json!({"captions": captions, "delta": delta.0, "overwrite": true}));
                }
                return;
            }
            // Plain drag is a simple Move (`insert: false`): it moves only the dragged clips without splitting
            // underlying tracks or shifting all following clips. Hold Cmd/Ctrl for an Insert Move (`insert: true`).
            exec(app, "timeline.move", json!({"moves": moves, "insert": insert, "linked": false, "copy": copying}));
            // Track Select (A / Shift+A) forces its rows along, captions included: their own command keeps the text
            // in step with the bars, and a caption that cannot go that far no longer voids the clip move above.
            if !copying && !insert && !captions.is_empty() {
                // A drag overwrites what it lands on, as the clips beside it do; without this the move
                // stops at the first neighbour and a subtitle dragged back cannot cover the one before it.
                exec(app, "captions.move", json!({"captions": captions, "delta": delta.0, "overwrite": true}));
            }
        }
        ClipEdit::Trim { clip, edge, kind, delta, linked, .. } => {
            if *delta == Tick::ZERO {
                return;
            }
            let edge_str = edge_name(*edge);
            let is_cap = app.session.active_sequence().is_some_and(|seq| is_caption(seq, clip.0));
            let in_selection =
                app.session.state.selection.iter().any(|c| c.0 == clip.0) || app.session.state.caption_selection.iter().any(|c| c.0 == clip.0);
            let total_selected = app.session.state.selection.len() + app.session.state.caption_selection.len();
            // Group trim: when multiple items (clips and/or SRT captions) are selected and the user
            // drags the edge of any selected item in regular trim mode, lengthen/shorten all of them together.
            if matches!(kind, TrimKind::Trim) && in_selection && total_selected > 1 {
                let clip_ids: Vec<u64> = app.session.state.selection.iter().map(|c| c.0).collect();
                let cap_ids: Vec<u64> = app.session.state.caption_selection.iter().map(|c| c.0).collect();
                if !clip_ids.is_empty() {
                    exec(app, "timeline.trim", json!({"clips": clip_ids, "edge": edge_str, "mode": "regular", "delta": delta.0, "linked": false}));
                }
                if !cap_ids.is_empty() {
                    exec(app, "captions.trim", json!({"captions": cap_ids, "edge": edge_str, "mode": "regular", "delta": delta.0}));
                }
                return;
            }
            if is_cap {
                // A caption trims over its neighbour, as a clip's regular trim does: without the mode the command keeps
                // the edge inside its own gap, so a caption followed by another could not be lengthened at all.
                let mode = if matches!(kind, TrimKind::Ripple) { "ripple" } else { "overwrite" };
                exec(app, "captions.trim", json!({"caption": clip.0, "edge": edge_str, "mode": mode, "delta": delta.0}));
                return;
            }
            match kind {
                TrimKind::Trim => exec(app, "timeline.trim", json!({"clip": clip.0, "edge": edge_str, "mode": "regular", "delta": delta.0, "linked": linked})),
                TrimKind::Ripple => exec(app, "timeline.trim", json!({"clip": clip.0, "edge": edge_str, "mode": "ripple", "delta": delta.0, "linked": linked})),
                TrimKind::Stretch => exec(app, "timeline.rateStretch", json!({"clip": clip.0, "edge": edge_str, "delta": delta.0, "linked": linked})),
                TrimKind::Remix => {
                    let duration = app.session.active_sequence().and_then(|seq| seq.find_item(ClipId(clip.0))).map(|(_, it)| it.duration + *delta);
                    if let Some(duration) = duration {
                        exec(app, "clip.remix", json!({"clip": clip.0, "duration": duration.0}));
                    }
                }
                _ => {}
            }
        }
        ClipEdit::Roll { left, right, delta, .. } => {
            if *delta != Tick::ZERO {
                exec(app, "timeline.roll", json!({"left": left.0, "right": right.0, "delta": delta.0}));
            }
        }
        ClipEdit::Slip { clip, delta, .. } => {
            if *delta != Tick::ZERO {
                exec(app, "timeline.slip", json!({"clip": clip.0, "delta": delta.0}));
            }
        }
        ClipEdit::Slide { clip, delta, .. } => {
            if *delta != Tick::ZERO {
                exec(app, "timeline.slide", json!({"clip": clip.0, "delta": delta.0}));
            }
        }
        ClipEdit::Cut { clip, at, all_tracks, .. } => {
            let caption = app.session.active_sequence().is_some_and(|seq| is_caption(seq, clip.0));
            match (caption, *all_tracks) {
                (true, true) => exec(app, "captions.split", json!({"time": at.0})),
                (true, false) => exec(app, "captions.split", json!({"caption": clip.0, "time": at.0})),
                (false, true) => exec(app, "timeline.razor", json!({"time": at.0})),
                (false, false) => exec(app, "timeline.razor", json!({"time": at.0, "clip": clip.0})),
            }
        }
        ClipEdit::Select { clips, add, .. } => {
            let mut ids: Vec<u64> = clips.iter().map(|c| c.0).collect();
            if *add {
                let state = &app.session.state;
                ids.extend(state.selection.iter().map(|c| c.0));
                ids.extend(state.caption_selection.iter().map(|c| c.0));
                ids.sort_unstable();
                ids.dedup();
            }
            set_selection(app, ids, false);
        }
        _ => {}
    }
}

/// Replaces the selection with `ids`; the caption ids go to the caption selection.
fn set_selection(app: &mut FilmcraftApp, ids: Vec<u64>, unlinked: bool) {
    // A click on a clip that is already selected keeps the subtitles the selection holds: `timeline.select`
    // without them clears the caption side, which is how a clip+subtitle block lost its subtitles on a drag.
    // Picking a clip that was not in the selection starts a new selection and drops the captions, or every
    // later drag of that clip would carry whatever the last caption selection was (`Overwrite Move Captions`).
    let keeping = !ids.is_empty() && ids.iter().all(|id| app.session.state.selection.iter().any(|c| c.0 == *id));
    let mut ids = ids;
    if keeping {
        for c in app.session.state.caption_selection.iter() {
            if !ids.contains(&c.0) {
                ids.push(c.0);
            }
        }
    }
    let (clips, captions) = split_captions(app.session.active_sequence(), ids);
    // Each command replaces the other kind of selection (`captions.select` without `add` clears the clips), so the clips
    // go first, and the captions join them.
    if !clips.is_empty() || captions.is_empty() {
        exec(app, "timeline.select", json!({"clips": clips, "linked": !unlinked}));
    }
    if !captions.is_empty() {
        exec(app, "captions.select", json!({"captions": captions, "add": !clips.is_empty()}));
    }
    // A caption picked on its own in the timeline brings the list to its row and the panel to the
    // Captions tab, so the block and the text field it edits stay in reach (upstream 93f1a81cd).
    if clips.is_empty() && captions.len() == 1 {
        // The ask carries no dock re-layout: `show_panel` re-lays the whole dock out under a click on a block,
        // which emptied the panel it was meant to open. The tab and the row are all the list needs.
        app.ui.text_tab = "Captions".into();
        app.ui.caption_reveal = Some(captions[0]);
    }
}

fn select(app: &mut FilmcraftApp, change: &SelectionChange<craft::timeline::ClipId>, unlinked: bool) {
    match change {
        SelectionChange::Set(ids) => set_selection(app, ids.iter().map(|c| c.0).collect(), unlinked),
        SelectionChange::Toggle(id) => {
            let caption = app.session.active_sequence().is_some_and(|seq| is_caption(seq, id.0));
            if caption {
                exec(app, "captions.select", json!({"captions": [id.0], "add": true, "toggle": true}));
            } else {
                exec(app, "timeline.select", json!({"clips": [id.0], "toggle": true, "linked": !unlinked}));
            }
        }
        SelectionChange::Clear => exec(app, "edit.deselectAll", json!({})),
        _ => {}
    }
}

fn open_clip(app: &mut FilmcraftApp, clip: craft::timeline::ClipId) {
    let Some(seq) = app.session.active_sequence() else { return };
    if is_caption(seq, clip.0) {
        app.show_panel(PanelKind::Text);
        app.ui.text_tab = "Captions".into();
        exec(app, "captions.goTo", json!({"caption": clip.0}));
        return;
    }
    let Some((_, item)) = seq.find_item(ClipId(clip.0)) else { return };
    if app.session.project.sequence(item.item).is_some() {
        exec(app, "timeline.select", json!({"clips": [clip.0]}));
        exec(app, "sequence.revealNested", json!({}));
        return;
    }
    // graphic clips have no source to show
    let has_source = app.session.project.item(item.item).is_some_and(|i| !matches!(i.kind, ItemKind::Sequence(_) | ItemKind::Graphic { .. }));
    if has_source {
        exec(app, "source.open", json!({"clip": clip.0}));
    }
}

fn playhead(app: &mut FilmcraftApp, event: &EditEvent<Tick>) {
    match event {
        EditEvent::Begin { .. } => {
            // the Source monitor runs on its own clock; `stop_for_scrub` leaves it alone
            app.stop_source();
            app.stop_for_scrub();
        }
        EditEvent::Cancel { .. } => {
            if let Some(before) = event.landed() {
                exec(app, "playhead.set", json!({"time": before.0}));
            }
        }
        _ => {
            if let Some(t) = event.value() {
                app.stop_for_scrub();
                exec(app, "playhead.set", json!({"time": (*t).max(Tick::ZERO).0}));
            }
        }
    }
}

fn work_area(app: &mut FilmcraftApp, event: &DragEvent<craft::timeline::TimeRange>) {
    let Some(end_limit) = app.session.active_sequence().map(|seq| seq.duration()) else { return };
    let (range, clamp) = match event {
        DragEvent::Commit(r) => (r, false),
        DragEvent::Set(r) => (r, true),
        _ => return,
    };
    let (start, end) = (range.start, if clamp { range.end().min(end_limit) } else { range.end() });
    // a double click past the end of the sequence leaves the bar as it is
    if end > start {
        exec(app, "sequence.setWorkArea", json!({"start": start.0, "end": end.0}));
    }
}

fn master_volume(app: &mut FilmcraftApp, event: &EditEvent<f32>) {
    let now = app.session.playhead();
    match event {
        EditEvent::Update { value, .. } => exec(app, "mixer.touch", json!({"strip": "Mix", "lane": LANE_VOLUME, "value": value, "time": now.0})),
        EditEvent::Commit { .. } => exec(app, "mixer.release", json!({"strip": "Mix", "lane": LANE_VOLUME, "time": now.0})),
        // Escape takes the touch back, samples recorded in a running pass included, as the Track Mixer's faders do
        EditEvent::Cancel { .. } => exec(app, "mixer.release", json!({"strip": "Mix", "lane": LANE_VOLUME, "time": now.0, "cancel": true})),
        EditEvent::Set { after, .. } => exec(app, "mixer.setValue", json!({"strip": "Mix", "lane": LANE_VOLUME, "value": after})),
        _ => {}
    }
}

fn transition(app: &mut FilmcraftApp, event: &EditEvent<TransitionEdit>) {
    let Some(edit) = committed(event) else { return };
    match edit {
        TransitionEdit::Span { id, span, .. } => {
            exec(app, "sequence.setTransition", json!({"transition": id, "start": span.start.0, "duration": span.duration.0}));
        }
        TransitionEdit::Roll { id, delta, .. } => {
            if *delta == Tick::ZERO {
                return;
            }
            let ends = app
                .session
                .active_sequence()
                .and_then(|seq| seq.all_tracks().find_map(|tr| tr.transitions.iter().find(|x| x.id == TransitionId(*id))))
                .and_then(|x| Some((x.from?, x.to?)));
            if let Some((left, right)) = ends {
                exec(app, "timeline.roll", json!({"left": left.0, "right": right.0, "delta": delta.0}));
            }
        }
        _ => {}
    }
}

fn switch_track(app: &mut FilmcraftApp, track: craft::timeline::TrackId, switch: TrackSwitch, value: bool, exclusive: bool) {
    let Some(seq) = app.session.active_sequence() else { return };
    if seq.caption_tracks.iter().any(|t| t.id.0 == track.0) {
        let key = match switch {
            TrackSwitch::Locked => "locked",
            TrackSwitch::Enabled => "enabled",
            _ => return,
        };
        exec(app, "captions.setTrack", json!({"track": track.0, key: value}));
        return;
    }
    let (command, key) = match switch {
        TrackSwitch::Locked => ("timeline.setTrack", "locked"),
        TrackSwitch::SyncLock => ("timeline.setTrack", "syncLock"),
        TrackSwitch::Enabled => ("timeline.setTrack", "enabled"),
        TrackSwitch::Muted => ("timeline.setTrack", "muted"),
        TrackSwitch::Solo => ("timeline.setTrack", "solo"),
        TrackSwitch::Targeted => ("timeline.setTargeting", "targeted"),
        TrackSwitch::SourcePatch => ("timeline.setTargeting", "sourcePatch"),
        _ => return,
    };
    // Alt: this track takes the value and every other track of its kind the opposite
    let others: Vec<u64> = if exclusive {
        let kind = seq.track(TrackId(track.0)).map(|t| t.kind);
        seq.all_tracks().filter(|t| Some(t.kind) == kind && t.id.0 != track.0).map(|t| t.id.0).collect()
    } else {
        Vec::new()
    };
    exec(app, command, json!({"track": track.0, key: value}));
    for other in others {
        exec(app, command, json!({"track": other, key: !value}));
    }
}

/// A value line's gesture: the engine command that sets what the line shows, as one undo step.
fn line(app: &mut FilmcraftApp, owner: LineOwner, event: &EditEvent<ValueLineEdit>) {
    let db = |position: f32| FADER_SCALE.value_at(&FADER_RANGE, f64::from(position));
    match (owner, event) {
        // a drag between two keyframes moves both by the change of the level under the pointer
        (
            LineOwner::Clip(clip),
            EditEvent::Begin { id, before: craft::behavior::Mixed::Same(ValueLineEdit::Level { between: Some((a, b)), position, .. }), .. },
        ) => {
            let keys = app
                .session
                .active_sequence()
                .and_then(|seq| seq.find_item(ClipId(clip.0)))
                .map(|(_, it)| crate::panels::timeline_volume::keys_at(it, &[*a, *b]));
            app.line_grabs.insert(*id, (db(*position), keys.unwrap_or_default()));
        }
        // a dragged key: the media time it sits at now, which each update moves on from
        (LineOwner::Clip(clip), EditEvent::Begin { id, before: craft::behavior::Mixed::Same(ValueLineEdit::MoveKey { from, position, .. }), .. }) => {
            let keys = app
                .session
                .active_sequence()
                .and_then(|seq| seq.find_item(ClipId(clip.0)))
                .map(|(_, it)| crate::panels::timeline_volume::keys_at(it, &[*from]));
            app.line_grabs.insert(*id, (db(*position), keys.unwrap_or_default()));
        }
        // a track's segment or keyframe: the lane's keys it grabbed, at their times (sequence ticks) and values
        (
            LineOwner::Track(track),
            EditEvent::Begin {
                id,
                before:
                    craft::behavior::Mixed::Same(
                        ValueLineEdit::Level { between: Some((a, b)), position, .. } | ValueLineEdit::MoveKey { from: a @ b, position, .. },
                    ),
                ..
            },
        ) => {
            let grabbed = app.session.active_sequence().and_then(|seq| seq.track(TrackId(track.0))).map(|tr| {
                let lane = app.ui.timeline.track_lanes.get(&track.0).cloned().unwrap_or_else(|| LANE_VOLUME.to_string());
                let level = super::super::timeline_automation::denorm(tr, &lane, *position);
                let keys =
                    tr.lane_keyframes(&lane).iter().filter(|k| k.time == *a || k.time == *b).map(|k| (k.time, k.value.as_f64().unwrap_or(level))).collect();
                (level, keys)
            });
            app.line_grabs.insert(*id, grabbed.unwrap_or_default());
        }
        (_, EditEvent::Commit { id, .. } | EditEvent::Cancel { id, .. }) => {
            app.line_grabs.remove(id);
        }
        _ => {}
    }
    // Begin, Commit and Cancel run no command: they only open, forget and revert the undo mark
    let edit = event.value().filter(|_| matches!(event, EditEvent::Update { .. } | EditEvent::Set { .. }));
    let Some(edit) = edit else {
        crate::value_edit::track(app, event);
        return;
    };
    // A key of its own for each gesture: the first update starts a new undo step instead of joining the one before.
    let gesture = |key: String| event.id().map_or(key.clone(), |id| format!("{key}:{id:?}"));
    if let (LineOwner::Clip(clip), ValueLineEdit::Level { between: Some(_), position, .. }) = (owner, edit) {
        let Some((from, keys)) = event.id().and_then(|id| app.line_grabs.get(&id)).cloned() else { return };
        let key = gesture(format!("line:clip:{}", clip.0));
        let delta = db(*position) - from;
        for (time, level) in keys {
            let value = (level + delta).clamp(*FADER_RANGE.start(), *FADER_RANGE.end());
            let params = json!({"clip": clip.0, "effect": "volume", "param": "level", "mediaTime": time.0, "value": value});
            if let Err(error) = crate::value_edit::run(app, event, "effects.setKeyframe", params, &key) {
                app.ui.status = error;
                break;
            }
        }
        return;
    }
    // The engine names a clip's keyframe by its media time: the key the line shows at `from` (or `at`).
    if let LineOwner::Clip(clip) = owner
        && let ValueLineEdit::MoveKey { from: shown, .. } | ValueLineEdit::DeleteKey { at: shown, .. } = edit
    {
        let Some((_, it)) = app.session.active_sequence().and_then(|seq| seq.find_item(ClipId(clip.0))) else { return };
        let grabbed = event.id().and_then(|id| app.line_grabs.get(&id)).and_then(|(_, keys)| keys.first().copied());
        let Some((now, _)) = grabbed.or_else(|| crate::panels::timeline_volume::keys_at(it, &[*shown]).first().copied()) else { return };
        let base = json!({"clip": clip.0, "effect": "volume", "param": "level", "mediaTime": now.0});
        let (command, params, moved) = match edit {
            ValueLineEdit::MoveKey { to, position, .. } => {
                let to = it.moving_source_time_at(*to);
                ("effects.moveKeyframe", with(base, json!({"to": to.0, "value": db(*position)})), Some((to, db(*position))))
            }
            _ => ("effects.deleteKeyframe", base, None),
        };
        let key = gesture(format!("line:clip:{}", clip.0));
        match crate::value_edit::run(app, event, command, params, &key) {
            Ok(_) => {
                if let (Some(id), Some(moved)) = (event.id(), moved)
                    && let Some((_, keys)) = app.line_grabs.get_mut(&id)
                {
                    *keys = vec![moved];
                }
            }
            Err(error) => app.ui.status = error,
        }
        return;
    }
    let Some(seq) = app.session.active_sequence() else { return };
    let (command, params, key) = match owner {
        LineOwner::Clip(clip) => {
            let base = json!({"clip": clip.0, "effect": "volume", "param": "level"});
            let key = format!("line:clip:{}", clip.0);
            match edit {
                ValueLineEdit::Level { between: None, position, .. } => ("effects.setParam", with(base, json!({"value": db(*position)})), key),
                ValueLineEdit::AddKey { at, position, .. } => ("effects.addKeyframe", with(base, json!({"time": at.0, "value": db(*position)})), key),
                _ => return,
            }
        }
        LineOwner::Track(track) => {
            let Some(tr) = seq.track(TrackId(track.0)) else { return };
            let lane = app.ui.timeline.track_lanes.get(&track.0).cloned().unwrap_or_else(|| LANE_VOLUME.to_string());
            let value = |position: f32| super::super::timeline_automation::denorm(tr, &lane, position);
            // the track by its id: a name can be another strip's ("Mix", "A2")
            let base = json!({"strip": tr.id.0, "lane": lane});
            let key = format!("line:track:{}:{lane}", track.0);
            let grabbed = event.id().and_then(|id| app.line_grabs.get(&id)).cloned();
            match edit {
                ValueLineEdit::Level { between: None, position, .. } => ("mixer.setValue", with(base, json!({"value": value(*position)})), key),
                // a segment: both its keys, at their own times, move by the change of the level under the pointer
                ValueLineEdit::Level { between: Some(_), position, .. } => {
                    let Some((from, keys)) = grabbed.filter(|(_, keys)| !keys.is_empty()) else { return };
                    let delta = value(*position) - from;
                    let keys: Vec<Value> = keys.iter().map(|(time, level)| json!([time.0, level + delta])).collect();
                    ("mixer.setKeyframe", with(base, json!({"keys": keys})), key)
                }
                // a keyframe: from where the last update left it
                ValueLineEdit::MoveKey { from, to, position, .. } => {
                    let now = grabbed.and_then(|(_, keys)| keys.first().map(|k| k.0)).unwrap_or(*from);
                    let level = value(*position);
                    let params = with(base, json!({"time": now.0, "newTime": to.0, "value": level}));
                    match crate::value_edit::run(app, event, "mixer.moveKeyframe", params, &gesture(key)) {
                        Ok(moved) => {
                            if let (Some(id), Some(time)) = (event.id(), moved["time"].as_i64())
                                && let Some((_, keys)) = app.line_grabs.get_mut(&id)
                            {
                                *keys = vec![(Tick(time), level)];
                            }
                        }
                        Err(error) => app.ui.status = error,
                    }
                    return;
                }
                ValueLineEdit::AddKey { at, position, .. } => ("mixer.setKeyframe", with(base, json!({"time": at.0, "value": value(*position)})), key),
                ValueLineEdit::DeleteKey { at, .. } => ("mixer.deleteKeyframe", with(base, json!({"time": at.0})), key),
                _ => return,
            }
        }
        _ => return,
    };
    let key = gesture(key);
    if let Err(error) = crate::value_edit::run(app, event, command, params, &key) {
        app.ui.status = error;
    }
}

/// `base` with the fields of `more` added.
fn with(mut base: Value, more: Value) -> Value {
    if let (Some(base), Value::Object(more)) = (base.as_object_mut(), more) {
        base.extend(more);
    }
    base
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn close_the_gap_snaps_near_neighbour_and_skips_moving_clips() {
        let mut session = filmcraft_engine::Session::default();
        session.execute("file.openDemoProject", serde_json::json!({})).expect("demo project");
        let seq = session.active_sequence().expect("demo sequence");
        let track = seq.video_tracks.first().expect("V1");
        let last = track.items.last().expect("last clip");
        let last_end = last.start + last.duration;
        let sliver = last_end + Tick::from_seconds_f64(0.03);
        let dur = Tick::from_seconds_f64(2.0);
        let synthetic_id = 999_999;

        // Landing 0.03s after last clip's end snaps flush to last_end without overlapping.
        assert_eq!(close_the_gap(seq, track.id, &[synthetic_id], Tick::ZERO, sliver, dur, true), last_end);
        // When snapping is off, the drop stays where placed.
        assert_eq!(close_the_gap(seq, track.id, &[synthetic_id], Tick::ZERO, sliver, dur, false), sliver);
        // Deliberate 0.15s nudge away from a neighbour is not pulled back.
        let intentional = last_end + Tick::from_seconds_f64(0.15);
        assert_eq!(close_the_gap(seq, track.id, &[synthetic_id], Tick::ZERO, intentional, dur, true), intentional);
        // Never snaps back onto the clip's own original start (prevents bounce-back).
        assert_eq!(close_the_gap(seq, track.id, &[synthetic_id], last_end, sliver, dur, true), sliver);
    }

    #[test]
    fn plain_drag_moves_without_splitting_underlying_tracks() {
        use craft::behavior::GestureId;
        use craft::timeline::ClipId as FwClip;

        let ctx = egui::Context::default();
        let mut session = filmcraft_engine::Session::default();
        session.execute("file.openDemoProject", serde_json::json!({})).expect("demo project");
        let mut app = crate::FilmcraftApp::new(session, &ctx);

        let seq_before = app.session.active_sequence().expect("seq").clone();
        let v1_before: Vec<(ClipId, Tick, Tick)> = seq_before.video_tracks[0].items.iter().map(|i| (i.id, i.start, i.duration)).collect();
        let v2_clip = seq_before.video_tracks[1].items[0].id;
        let v2_start = seq_before.video_tracks[1].items[0].start;
        let delta = Tick::from_seconds_f64(2.0);

        let moved_edit = ClipEdit::Move { clips: vec![FwClip(v2_clip.0)], delta, track_delta: 0, new_track: false, copy: false, insert: false };
        let edit = TimelineEdit::Clip(EditEvent::commit(GestureId::new(1), craft::behavior::Mixed::Same(moved_edit.clone()), moved_edit));
        apply(&mut app, &ctx, vec![edit]);

        let seq_after = app.session.active_sequence().expect("seq");
        let v1_after: Vec<(ClipId, Tick, Tick)> = seq_after.video_tracks[0].items.iter().map(|i| (i.id, i.start, i.duration)).collect();
        assert_eq!(v1_after, v1_before, "plain drag on V2 must not split or shift V1");
        let (_, moved) = seq_after.find_item(v2_clip).expect("moved clip");
        assert_eq!(moved.start, v2_start + delta);
        let history = app.session.execute("history.list", serde_json::json!({})).expect("history");
        let undo = history["undo"].as_array().expect("undo array");
        assert_eq!(undo.last().and_then(|v| v.as_str()), Some("Move"), "plain drag records Move, not Move (Insert)");
    }
}
