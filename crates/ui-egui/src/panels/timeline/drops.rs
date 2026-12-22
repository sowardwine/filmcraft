//! What the Timeline does with a hovering and a released drop: the preview rule per payload
//! type, the command a release runs, and the empty state's drop target.

use std::any::Any;
use std::sync::Arc;

use craft::behavior::DropOperation;
use craft::timeline::ui::{DropBand, DropHover, DropPreview, TimelineDrop};
use craft::timeline::{TrackId as LaneId, TrackKind as LaneKind};
use craft::ui::runtime::drag::{DropMark, DropTarget, OsFiles};
use egui::{Pos2, Rect};
use filmcraft_project::{ClipId, ItemId, Sequence, TrackId, TrackKind};
use filmcraft_time::{Tick, TimeRange};
use serde_json::{Value, json};

use crate::FilmcraftApp;
use crate::drag::DragPayload;
use crate::panels::source_drag::SourceDrag;

/// Where a drop is, as the hover and the release both report it.
#[derive(Clone, Copy)]
struct Spot {
    track: Option<LaneId>,
    new_track: Option<LaneKind>,
    at: Tick,
    /// Cmd (Ctrl off macOS) is held: the drop inserts.
    cmd: bool,
}

impl Spot {
    fn of_hover<P>(hover: &DropHover<'_, P>) -> Self {
        Spot { track: hover.track, new_track: hover.new_track, at: hover.at, cmd: hover.mods.cmd }
    }

    fn of_drop<P>(drop: &TimelineDrop<P>) -> Self {
        Spot { track: drop.track, new_track: drop.new_track, at: drop.at, cmd: drop.mods.cmd }
    }
}

fn kind_of(kind: LaneKind) -> Option<TrackKind> {
    match kind {
        LaneKind::Video => Some(TrackKind::Video),
        LaneKind::Audio => Some(TrackKind::Audio),
        _ => None,
    }
}

fn lane_kind(kind: TrackKind) -> LaneKind {
    match kind {
        TrackKind::Video => LaneKind::Video,
        TrackKind::Audio => LaneKind::Audio,
    }
}

fn lane_id(id: TrackId) -> LaneId {
    LaneId(id.0)
}

/// Where a dropped item lands: on a row, or on a new track below the rows.
enum Dest {
    Row { kind: TrackKind, index: usize, id: u64 },
    New(TrackKind),
}

/// The destination of `item` at `spot`: matches the item's actual streams, reuses an existing
/// unlocked track that is free at `spot.at` before creating a new track, and only refuses when the
/// item carries neither enabled video nor audio.
fn destination(app: &FilmcraftApp, seq: &Sequence, spot: &Spot, item: ItemId, source: Option<SourceDrag>) -> Option<Dest> {
    let (has_v, has_a) = app.session.project.source_streams(item);
    let wants_v = has_v && source.is_none_or(|s| s.video);
    let wants_a = has_a && source.is_none_or(|s| s.audio);
    let carries = |kind: TrackKind| match kind {
        TrackKind::Video => wants_v,
        TrackKind::Audio => wants_a,
    };
    let pick_free_or_new = |kind: TrackKind, start_index: usize| -> Dest {
        let tracks = seq.tracks(kind);
        // Prefer the hovered/start track or an existing unlocked free track above it before adding a new track.
        for (i, t) in tracks.iter().enumerate().skip(start_index).chain(tracks.iter().enumerate().take(start_index)) {
            if !t.locked && !held_by_another(app, seq, t.id, spot.at, item) {
                return Dest::Row { kind, index: i, id: t.id.0 };
            }
        }
        Dest::New(kind)
    };

    if let Some(id) = spot.track {
        let track = seq.track(TrackId(id.0))?;
        let kind = if carries(track.kind) {
            track.kind
        } else {
            let other = if track.kind == TrackKind::Video { TrackKind::Audio } else { TrackKind::Video };
            if carries(other) { other } else { return None }
        };
        if kind == track.kind {
            let index = seq.tracks(kind).iter().position(|t| t.id == track.id)?;
            // Explicit Insert (Cmd/Ctrl) or dropping on an unlocked free spot lands directly on this track.
            if !track.locked && (spot.cmd || !held_by_another(app, seq, track.id, spot.at, item)) {
                return Some(Dest::Row { kind, index, id: track.id.0 });
            }
            return Some(pick_free_or_new(kind, index.saturating_add(1)));
        }
        return Some(pick_free_or_new(kind, 0));
    }

    if let Some(raw_kind) = spot.new_track.and_then(kind_of) {
        let kind = if carries(raw_kind) {
            raw_kind
        } else {
            let other = if raw_kind == TrackKind::Video { TrackKind::Audio } else { TrackKind::Video };
            if carries(other) { other } else { return None }
        };
        return Some(Dest::New(kind));
    }

    // Bare timeline space (e.g. empty sequence area): route to a free track of the item's primary stream or create one.
    let primary = if wants_v {
        TrackKind::Video
    } else if wants_a {
        TrackKind::Audio
    } else {
        return None;
    };
    Some(pick_free_or_new(primary, 0))
}

/// Whether `track` already shows a clip other than `item` at `at`, so a Source drop beside it needs a track of its own.
fn held_by_another(app: &FilmcraftApp, seq: &Sequence, track: TrackId, at: filmcraft_time::Tick, item: ItemId) -> bool {
    let _ = app;
    let _ = item;
    seq.track(track).is_some_and(|t| t.items.iter().any(|i| i.start <= at && at < i.end()))
}

/// The `(video, audio)` destination track ids of a drop on the row `index` of `kind`: the other kind
/// goes on the track of the same number, else the first.
fn pair(seq: &Sequence, kind: TrackKind, index: usize, id: u64) -> (Value, Value) {
    match kind {
        TrackKind::Video => (json!(id), json!(seq.audio_tracks.get(index).or(seq.audio_tracks.first()).map(|t| t.id.0))),
        TrackKind::Audio => (json!(seq.video_tracks.get(index).or(seq.video_tracks.first()).map(|t| t.id.0)), json!(id)),
    }
}

/// #1887: the rows a Project drop fills, as bands named `dropPreview.<V or A><n>`: the picture from
/// the video destination up, the sound from the audio destination down.
fn bands(seq: &Sequence, dest: &Dest, (vlanes, alanes): (usize, usize), range: TimeRange, cmd: bool) -> Vec<DropBand> {
    // first track index of each kind, `None` = a new track the drop adds
    let (video_first, audio_first) = match dest {
        Dest::Row { kind: TrackKind::Video, index, .. } => (Some(*index), Some(if *index < seq.audio_tracks.len() { *index } else { 0 })),
        Dest::Row { kind: TrackKind::Audio, index, .. } => (Some(if *index < seq.video_tracks.len() { *index } else { 0 }), Some(*index)),
        Dest::New(TrackKind::Video) => (None, (seq.video_tracks.len() < seq.audio_tracks.len()).then_some(seq.video_tracks.len())),
        Dest::New(TrackKind::Audio) => ((seq.audio_tracks.len() < seq.video_tracks.len()).then_some(seq.audio_tracks.len()), None),
    };
    let mut bands = Vec::new();
    for (kind, first, lanes, letter) in [(TrackKind::Video, video_first, vlanes, 'V'), (TrackKind::Audio, audio_first, alanes, 'A')] {
        for lane in 0..lanes {
            let band = match first {
                Some(i) => {
                    let at = i.saturating_add(lane);
                    seq.tracks(kind).get(at).map(|t| DropBand::new(range, format!("dropPreview.{letter}{}", at.saturating_add(1))).track(lane_id(t.id)))
                }
                None => (lane == 0 && matches!(dest, Dest::New(k) if *k == kind))
                    .then(|| DropBand::new(range, format!("dropPreview.{letter}{}", seq.tracks(kind).len().saturating_add(1))).new_track(lane_kind(kind))),
            };
            if let Some(band) = band {
                bands.push(if bands.is_empty() && cmd { band.tag(tl!("Insert").to_string()) } else { band });
            }
        }
    }
    bands
}

/// The bands a clip move shows while dragging: landing ghosts on existing target tracks (G4) plus
/// ghosts past the outer row (`newTrackPreview.<clip>`).
pub(crate) fn move_bands(targets: &[(ClipId, TrackId, Tick, Tick)], ghosts: &[(ClipId, TrackKind, Tick, Tick)]) -> Vec<DropBand> {
    let mut out: Vec<DropBand> = targets
        .iter()
        .map(|(clip, tid, start, duration)| DropBand::new(TimeRange::new(*start, *duration), format!("movePreview.{}", clip.0)).track(lane_id(*tid)))
        .collect();
    out.extend(ghosts.iter().map(|(clip, kind, start, duration)| {
        DropBand::new(TimeRange::new(*start, *duration), format!("newTrackPreview.{}", clip.0)).new_track(lane_kind(*kind))
    }));
    out
}

/// The duration the item takes as a drop, and the source range placement counts lanes over.
fn spans(app: &FilmcraftApp, seq: &Sequence, item: ItemId, source: Option<SourceDrag>) -> (Tick, TimeRange) {
    let rate = seq.settings.frame_rate;
    let still = app.session.prefs.timeline.still_duration(rate);
    let is_still = app.session.project.item(item).and_then(|i| i.as_media()).is_some_and(|m| m.info.kind == filmcraft_media::MediaKind::Still);
    let dur = source
        .map(|s| s.range.duration)
        .unwrap_or_else(|| app.session.project.item(item).map(|i| i.duration()).filter(|d| d.0 > 0 && !is_still).unwrap_or(still));
    (dur, source.map_or(TimeRange::new(Tick::ZERO, dur), |s| s.range))
}

/// The clip an Option/Alt drop would replace: the one under the pointer on the hovered row, with the range it covers.
/// Replacing keeps the clip's place, duration, effects, keyframes and markers, so the preview is its own outline.
fn alt_target(seq: &Sequence, spot: &Spot) -> Option<(LaneId, ClipId, TimeRange)> {
    let tid = TrackId(spot.track?.0);
    let track = seq.track(tid)?;
    track.items.iter().find_map(|it| {
        let end = it.start + it.duration;
        (it.start <= spot.at && spot.at < end).then(|| (LaneId(tid.0), it.id, TimeRange::new(it.start, it.duration)))
    })
}

fn item_preview(app: &FilmcraftApp, seq: &Sequence, spot: &Spot, item: ItemId, source: Option<SourceDrag>, alt: bool) -> Option<DropPreview> {
    // Option/Alt over a clip replaces its media where it stands, so the preview is that clip's own range.
    if alt && let Some((tid, _, range)) = alt_target(seq, spot) {
        return Some(DropPreview::Bands(vec![DropBand::new(range, "dropPreview.replace".to_string()).track(tid)]));
    }
    let dest = destination(app, seq, spot, item, source)?;
    let (dur, range) = spans(app, seq, item, source);
    let lanes = app.session.placement_lanes(item, range, source.is_none_or(|s| s.video), source.is_none_or(|s| s.audio));
    let bands = bands(seq, &dest, lanes, TimeRange::new(spot.at, dur), spot.cmd);
    (!bands.is_empty()).then_some(DropPreview::Bands(bands))
}

/// The video track under the drop, for a template.
fn video_row<'s>(seq: &'s Sequence, spot: &Spot) -> Option<&'s filmcraft_project::Track> {
    seq.track(TrackId(spot.track?.0)).filter(|t| t.kind == TrackKind::Video)
}

fn template_preview(app: &FilmcraftApp, seq: &Sequence, spot: &Spot) -> Option<DropPreview> {
    // A rule has no time axis, so the outline covers the default still duration
    let span = TimeRange::new(spot.at, app.session.prefs.timeline.still_duration(seq.settings.frame_rate));
    Some(match video_row(seq, spot) {
        Some(track) => DropPreview::outline(lane_id(track.id), span),
        None => DropPreview::placeholder(None, spot.at, tl!("Graphics template").to_string()),
    })
}

/// The clip under a drop on a track.
struct Landing {
    clip: ClipId,
    start: Tick,
    end: Tick,
    track: LaneId,
    kind: TrackKind,
    locked: bool,
}

// The drop reports a row and a frame-snapped time, not a clip; the clip is the one on the row at that time
fn landing(seq: &Sequence, spot: &Spot) -> Option<Landing> {
    let track = seq.track(TrackId(spot.track?.0))?;
    let it = track.items.iter().find(|i| i.start <= spot.at && spot.at < i.end())?;
    Some(Landing { clip: it.id, start: it.start, end: it.end(), track: lane_id(track.id), kind: track.kind, locked: track.locked })
}

fn transition_kind(effect: &str) -> Option<TrackKind> {
    filmcraft_project::find_effect(effect).and_then(|d| match d.kind {
        filmcraft_project::EffectKind::VideoTransition => Some(TrackKind::Video),
        filmcraft_project::EffectKind::AudioTransition => Some(TrackKind::Audio),
        _ => None,
    })
}

/// A transition dropped over a clip's edge: the command parameters and what the preview shows.
struct TransitionPlan {
    params: Value,
    range: TimeRange,
    cut: Tick,
    label: String,
}

/// Snaps the drop to the cut: Start at Cut, Center at Cut or End at Cut, by where the drop is
/// relative to it (beyond half the transition's span). `None` on a wrong-kind or locked track.
fn transition_plan(app: &FilmcraftApp, seq: &Sequence, effect: &str, l: &Landing, at: Tick) -> Option<TransitionPlan> {
    let kind = transition_kind(effect)?;
    if kind != l.kind || l.locked {
        return None;
    }
    let edge = if at - l.start < l.end - at { "in" } else { "out" };
    let mut params = json!({"effect": effect, "clip": l.clip.0, "edge": edge});
    let (_, tr) = filmcraft_engine::commands::preview_transition(&app.session, &params, kind).ok()?;
    let cut = if edge == "in" { l.start } else { l.end };
    let half = tr.duration.mul_ratio(1, 2);
    let align = if at < cut - half {
        filmcraft_edit::transitions::Alignment::End
    } else if at > cut + half {
        filmcraft_edit::transitions::Alignment::Start
    } else {
        filmcraft_edit::transitions::Alignment::Center
    };
    params["align"] = json!(align.id());
    let (_, tr) = filmcraft_engine::commands::preview_transition(&app.session, &params, kind).ok()?;
    let label = crate::i18n::I18N
        .t(crate::i18n::lang(), filmcraft_edit::transitions::alignment(&tr, cut, seq.settings.frame_rate.frame_duration()).label())
        .to_string();
    Some(TransitionPlan { params, range: TimeRange::new(tr.start, tr.duration), cut, label })
}

fn effect_preview(app: &FilmcraftApp, seq: &Sequence, spot: &Spot, effect: &str) -> Option<DropPreview> {
    let l = landing(seq, spot)?;
    if transition_kind(effect).is_some() {
        let plan = transition_plan(app, seq, effect, &l, spot.at)?;
        return Some(DropPreview::span(l.track, plan.range, plan.cut, plan.label));
    }
    Some(DropPreview::outline(l.track, TimeRange::new(l.start, l.end - l.start)))
}

/// The preview rule of the items, sources, templates, effects and Media Browser files dragged over
/// the Timeline; bins are refused.
pub(crate) fn rule(app: &FilmcraftApp) -> impl Fn(&DropHover<'_, DragPayload>) -> Option<DropPreview> + '_ {
    move |hover| {
        let seq = app.session.active_sequence()?;
        let spot = Spot::of_hover(hover);
        let alt_now = hover.mods.alt;
        app.drop_replace.set(alt_now.then(|| alt_target(seq, &spot)).flatten().map(|(_, clip, _)| clip));
        match hover.payload {
            DragPayload::Item(items) => item_preview(app, seq, &spot, *items.first()?, None, hover.mods.alt),
            DragPayload::Source(source) => item_preview(app, seq, &spot, source.item, Some(*source), hover.mods.alt),
            DragPayload::Template(_) => template_preview(app, seq, &spot),
            DragPayload::Effect(effect) => effect_preview(app, seq, &spot, effect),
            DragPayload::Files(paths) if !paths.is_empty() => Some(files_placeholder(seq, &spot, paths.len())),
            _ => None,
        }
    }
}

/// A placeholder where `count` dropped files would start: on the hovered row, else the first
/// video track.
fn files_placeholder(seq: &Sequence, spot: &Spot, count: usize) -> DropPreview {
    let track = spot.track.or_else(|| seq.video_tracks.first().map(|t| lane_id(t.id)));
    let label = if count == 1 { tl!("1 file").to_string() } else { tlf!("{n} files", n = count) };
    DropPreview::placeholder(track, spot.at, label)
}

/// The paths of the OS files that have one; a handle-only file reaches the window intake instead.
fn paths_of(files: &OsFiles) -> Vec<String> {
    files.files.iter().filter_map(|f| f.path.as_ref()).map(|p| p.to_string_lossy().to_string()).collect()
}

/// The preview rule of OS files over the Timeline: a placeholder where they would start, only while
/// dropping imports to the Timeline and at least one file has a path.
pub(crate) fn files_rule(app: &FilmcraftApp) -> impl Fn(&DropHover<'_, OsFiles>) -> Option<DropPreview> + '_ {
    move |hover| {
        if !app.session.prefs.timeline.drop_import_to_timeline || paths_of(hover.payload).is_empty() {
            return None;
        }
        let seq = app.session.active_sequence()?;
        Some(files_placeholder(seq, &Spot::of_hover(hover), hover.payload.files.len()))
    }
}

/// Runs a released drop: places items, sources and OS files, applies templates and effects.
pub(crate) fn apply(app: &mut FilmcraftApp, ctx: &egui::Context, drop: &TimelineDrop<Arc<dyn Any + Send + Sync>>) {
    let spot = Spot::of_drop(drop);
    // the release can arrive without the modifiers the hover saw, so read the key as well
    let alt = drop.mods.alt || ctx.input(|i| i.modifiers.alt) || app.drop_replace.get().is_some();
    if let Some(payload) = drop.payload.downcast_ref::<DragPayload>() {
        match payload {
            DragPayload::Item(items) => {
                // Option/Alt over a clip replaces its media where it stands instead of adding another clip.
                let target = alt.then(|| app.session.active_sequence().and_then(|seq| alt_target(seq, &spot))).flatten();
                if let Some((_, clip, _)) = target.or_else(|| app.drop_replace.get().map(|c| (LaneId(0), c, TimeRange::new(Tick::ZERO, Tick::ZERO)))) {
                    replace_items(app, ctx, clip, items);
                    return;
                }
                place_items(app, ctx, &spot, items, None)
            }
            DragPayload::Source(source) => place_items(app, ctx, &spot, &[source.item], Some(*source)),
            DragPayload::Template(template) => apply_template(app, &spot, template),
            DragPayload::Effect(effect) => apply_effect(app, &spot, effect),
            DragPayload::Files(paths) => place_browser_files(app, ctx, &spot, paths),
            DragPayload::Bin(_) => {}
        }
    } else if let Some(files) = drop.payload.downcast_ref::<OsFiles>() {
        place_files(app, ctx, &spot, files);
    }
}

fn fail(app: &mut FilmcraftApp, e: impl ToString) {
    app.ui.status = e.to_string();
}

/// Places the dropped items as one edit: several selected items go back to back.
/// Replaces the media of `clip` with each dropped item, keeping its place, duration, effects, keyframes and the
/// transitions around it — they hang off the clip, not off its media.
fn replace_items(app: &mut FilmcraftApp, ctx: &egui::Context, clip: ClipId, items: &[ItemId]) {
    for item in items {
        let params = json!({ "clips": [clip.0], "item": item.0 });
        if let Err(e) = crate::panels::clip_mismatch::execute(app, ctx, "clip.replaceFromBin", params) {
            fail(app, e);
            return;
        }
    }
}

fn place_items(app: &mut FilmcraftApp, ctx: &egui::Context, spot: &Spot, items: &[ItemId], source: Option<SourceDrag>) {
    let Some(first) = items.first() else { return };
    let params = {
        let Some(seq) = app.session.active_sequence() else { return };
        let Some(dest) = destination(app, seq, spot, *first, source) else { return };
        let (has_v, has_a) = app.session.project.source_streams(*first);
        let wants_v = has_v && source.is_none_or(|s| s.video);
        let wants_a = has_a && source.is_none_or(|s| s.audio);
        let (video, audio) = match dest {
            Dest::Row { kind, index, id } => {
                let (v, a) = pair(seq, kind, index, id);
                (if wants_v { v } else { Value::Null }, if wants_a { a } else { Value::Null })
            }
            // A Source range that needs a fresh row takes a fresh row for its other stream too.
            Dest::New(TrackKind::Video) if source.is_some() => (if wants_v { json!("new") } else { Value::Null }, if wants_a { json!("new") } else { Value::Null }),
            Dest::New(TrackKind::Audio) if source.is_some() => (if wants_v { json!("new") } else { Value::Null }, if wants_a { json!("new") } else { Value::Null }),
            // When landing on a new track, only request `"new"` for streams the item actually carries.
            Dest::New(TrackKind::Video) => {
                let paired = seq.audio_tracks.get(seq.video_tracks.len()).filter(|t| !t.locked && !held_by_another(app, seq, t.id, spot.at, *first));
                (
                    if wants_v { json!("new") } else { Value::Null },
                    if wants_a { paired.map_or(json!("new"), |t| json!(t.id.0)) } else { Value::Null },
                )
            }
            Dest::New(TrackKind::Audio) => {
                let paired = seq.video_tracks.get(seq.audio_tracks.len()).filter(|t| !t.locked && !held_by_another(app, seq, t.id, spot.at, *first));
                (
                    if wants_v { paired.map_or(json!("new"), |t| json!(t.id.0)) } else { Value::Null },
                    if wants_a { json!("new") } else { Value::Null },
                )
            }
        };
        let mut params = json!({"time": spot.at.0, "insert": spot.cmd});
        if !video.is_null() {
            params["track"] = video;
        }
        if !audio.is_null() {
            params["audioTrack"] = audio;
        }
        match items {
            [one] => params["item"] = json!(one.0),
            many => params["items"] = json!(many.iter().map(|i| i.0).collect::<Vec<_>>()),
        }
        if let Some(source) = source {
            params["sourceIn"] = json!(source.range.start.0);
            params["duration"] = json!(source.range.duration.0);
            params["video"] = json!(source.video);
            params["audio"] = json!(source.audio);
        }
        params
    };
    if let Err(e) = crate::panels::clip_mismatch::execute(app, ctx, "timeline.place", params) {
        fail(app, e);
    }
}

fn apply_template(app: &mut FilmcraftApp, spot: &Spot, template: &str) {
    let mut params = json!({"template": template, "time": spot.at.0});
    if let Some(seq) = app.session.active_sequence()
        && let Some(track) = video_row(seq, spot)
        && let Some(index) = seq.video_tracks.iter().position(|t| t.id == track.id)
    {
        params["track"] = json!(index);
    }
    if let Err(e) = app.session.execute("graphics.template.apply", params) {
        fail(app, e);
    }
}

fn apply_effect(app: &mut FilmcraftApp, spot: &Spot, effect: &str) {
    let (clip, transition) = {
        let Some(seq) = app.session.active_sequence() else { return };
        let Some(l) = landing(seq, spot) else { return };
        let transition = if transition_kind(effect).is_some() {
            let Some(plan) = transition_plan(app, seq, effect, &l, spot.at) else { return };
            Some(plan.params)
        } else {
            None
        };
        (l.clip, transition)
    };
    // When dropping an effect or preset onto a clip that is part of a multi-clip selection, apply
    // it to every selected clip in one undo step instead of only the hovered clip.
    let multi = app.session.state.selection.contains(&clip) && app.session.state.selection.len() > 1;
    let targets: Vec<u64> = if multi {
        app.session.state.selection.iter().map(|c| c.0).collect()
    } else {
        vec![clip.0]
    };
    let result = if let Some(name) = effect.strip_prefix("preset:") {
        app.session.execute("presets.apply", json!({"preset": name, "clips": targets}))
    } else if let Some(name) = effect.strip_prefix(crate::drag::LUMETRI_PRESET_PREFIX) {
        app.session.execute("lumetri.applyPreset", json!({"name": name, "clips": targets}))
    } else if let Some(params) = transition {
        app.session.execute("effects.apply", params)
    } else {
        app.session.execute("effects.apply", json!({"effect": effect, "clips": targets}))
    };
    match result {
        Ok(_) => {
            if !multi && let Err(e) = app.session.execute("timeline.select", json!({"clips": [clip.0]})) {
                fail(app, e);
            }
        }
        Err(e) => fail(app, e),
    }
}

/// Imports the dropped files that have a path and places the new items end to end from the drop
/// point, as one edit.
fn place_files(app: &mut FilmcraftApp, ctx: &egui::Context, spot: &Spot, files: &OsFiles) {
    let paths = paths_of(files);
    if paths.is_empty() {
        return;
    }
    let count = paths.len();
    let items = app.import_paths(ctx, paths);
    // Ask before files land on the Timeline (Settings ▸ Editing), the same question a Media Browser drop asks.
    if app.session.prefs.timeline.confirm_drop_to_timeline {
        app.pending_files_drop = Some(PendingFiles { items, spot: *spot });
        app.ui.status = tlf!("{n} files are in the project; choose whether they also go on the Timeline", n = count).into();
        return;
    }
    place_imported(app, ctx, spot, &items);
}

/// Places Media Browser files: a file already in the project as its item, the others imported
/// first, so a drag imports only what is new (#1360).
fn place_browser_files(app: &mut FilmcraftApp, ctx: &egui::Context, spot: &Spot, paths: &[std::path::PathBuf]) {
    let paths: Vec<String> = paths.iter().map(|p| p.to_string_lossy().to_string()).collect();
    let items = browser_items(app, ctx, &paths);
    // Ask before files land on the Timeline (Settings ▸ Editing): the import already happened, so
    // refusing costs nothing and the files stay in the project, ready to drag again.
    if app.session.prefs.timeline.confirm_drop_to_timeline {
        app.pending_files_drop = Some(crate::panels::timeline::drops::PendingFiles { items, spot: *spot });
        app.ui.status = tlf!("{n} files are in the project; choose whether they also go on the Timeline", n = paths.len()).into();
        return;
    }
    place_imported(app, ctx, spot, &items);
}

/// Media Browser files as items, in the order they were dragged: a file already in the project as
/// its item, the others imported first. A file that does not import is left out; an import its path
/// does not lead back to still goes in, after the rest.
fn browser_items(app: &mut FilmcraftApp, ctx: &egui::Context, paths: &[String]) -> Vec<ItemId> {
    let known = |app: &FilmcraftApp, path: &String| filmcraft_engine::media_browser::item_for_path(&app.session, path.as_str());
    let fresh: Vec<String> = paths.iter().filter(|p| known(app, p).is_none()).cloned().collect();
    let imported = if fresh.is_empty() { Vec::new() } else { app.import_paths(ctx, fresh) };
    let mut items: Vec<ItemId> = paths.iter().filter_map(|p| known(app, p)).collect();
    for item in imported {
        if !items.contains(&item) {
            items.push(item);
        }
    }
    items
}

/// Files the drop put in the project, waiting for the person to say whether they also go on the Timeline.
#[derive(Clone)]
pub(crate) struct PendingFiles {
    items: Vec<ItemId>,
    spot: Spot,
}

/// Shows the question a files drop asks when Settings ▸ Editing ▸ "Confirm before adding files to the Timeline" is on.
pub(crate) fn pending_files_dialog(app: &mut FilmcraftApp, ui: &mut egui::Ui) {
    use craft::ui::contract::{Bind, Props as _, Show as _, ShowContainer as _};
    use craft::ui::dialog::{Dialog, DialogResult};
    use craft::ui::display::Text;
    use craft::ui::sections::{DialogRole, FooterButton};

    let Some(pending) = app.pending_files_drop.clone() else { return };
    let mut open = true;
    let shown = Dialog::new(tl!("Files dropped on the Timeline"))
        .automation_key("timeline.confirmDrop")
        .opened(Bind::bound(&mut open))
        .buttons([
            FooterButton::new(tl!("Keep in Project"), DialogRole::Cancel).key("keep"),
            FooterButton::new(tl!("Add to Sequence"), DialogRole::Accept).key("add"),
        ])
        .show(ui, |ui, _| {
            Text::new(tlf!("{n} files are in the project. Add them to the Sequence too?", n = pending.items.len())).show(ui);
        });
    if let Some(answer) = shown.output.result(|| ()) {
        match answer {
            DialogResult::Ok(()) => {
                place_imported(app, ui.ctx(), &pending.spot, &pending.items);
                app.pending_files_drop = None;
            }
            _ => app.pending_files_drop = None,
        }
    }
}

/// Places `items` back to back from the drop, respecting P0-A (new track if the hovered row is occupied).
fn place_imported(app: &mut FilmcraftApp, ctx: &egui::Context, spot: &Spot, items: &[ItemId]) {
    let Some(first) = items.first() else { return };
    let params = {
        let Some(seq) = app.session.active_sequence() else { return };
        let track = spot.track.and_then(|id| seq.track(TrackId(id.0))).or_else(|| seq.video_tracks.first());
        let Some(track) = track else { return };
        let (video, audio) = if !spot.cmd && held_by_another(app, seq, track.id, spot.at, *first) {
            (json!("new"), json!("new"))
        } else {
            let Some(index) = seq.tracks(track.kind).iter().position(|t| t.id == track.id) else { return };
            pair(seq, track.kind, index, track.id.0)
        };
        let ids: Vec<u64> = items.iter().map(|i| i.0).collect();
        json!({"items": ids, "track": video, "audioTrack": audio, "time": spot.at.0, "insert": spot.cmd})
    };
    if let Err(e) = crate::panels::clip_mismatch::execute(app, ctx, "timeline.place", params) {
        fail(app, e);
    }
}

/// What a drop on the empty Timeline carries.
pub(crate) enum EmptyDrop {
    /// Project items: they make the sequence.
    Items(Vec<ItemId>),
    /// OS files still to import.
    Paths(Vec<String>),
    /// Media Browser files: those already in the project go in as their items, the others are imported.
    BrowserFiles(Vec<String>),
}

/// The empty Timeline's drop target over `rect`; `import` is the "drop imports to the timeline"
/// setting, which OS files need.
pub(crate) struct EmptyTarget {
    rect: Rect,
    import: bool,
}

/// The empty state's drop target.
pub(crate) fn empty_rule(rect: Rect, import: bool) -> EmptyTarget {
    EmptyTarget { rect, import }
}

impl DropTarget<DragPayload> for EmptyTarget {
    type Drop = EmptyDrop;

    fn accept(&self, payload: &DragPayload, _at: Pos2, _op: DropOperation) -> Option<EmptyDrop> {
        match payload {
            DragPayload::Item(items) if !items.is_empty() => Some(EmptyDrop::Items(items.clone())),
            DragPayload::Files(paths) if !paths.is_empty() => Some(EmptyDrop::BrowserFiles(paths.iter().map(|p| p.to_string_lossy().to_string()).collect())),
            _ => None,
        }
    }

    fn mark(&self, _drop: &EmptyDrop) -> DropMark {
        DropMark::Into(self.rect)
    }
}

impl DropTarget<OsFiles> for EmptyTarget {
    type Drop = EmptyDrop;

    fn accept(&self, payload: &OsFiles, _at: Pos2, _op: DropOperation) -> Option<EmptyDrop> {
        let paths = paths_of(payload);
        (self.import && !paths.is_empty()).then_some(EmptyDrop::Paths(paths))
    }

    fn mark(&self, _drop: &EmptyDrop) -> DropMark {
        DropMark::Into(self.rect)
    }
}

/// Makes the first sequence from a drop on the empty Timeline: project items in selection order in one
/// undo step; files are imported, the first makes the sequence and the rest follow it back to back.
pub(crate) fn empty_apply(app: &mut FilmcraftApp, ctx: &egui::Context, drop: EmptyDrop) {
    match drop {
        EmptyDrop::Items(items) => {
            let ids: Vec<u64> = items.iter().map(|i| i.0).collect();
            if let Err(e) = app.session.execute("file.newSequence", json!({"fromItems": ids})) {
                fail(app, e);
            }
        }
        EmptyDrop::Paths(paths) => {
            let items = app.import_paths(ctx, paths);
            sequence_from(app, &items);
        }
        EmptyDrop::BrowserFiles(paths) => {
            let items = browser_items(app, ctx, &paths);
            sequence_from(app, &items);
        }
    }
}

/// Makes a sequence from the first of `items` and places the rest back to back after it, each from
/// the end of what is placed so far: the length the placement gave a clip (a still's is the Still
/// Image Default Duration), not its media's.
fn sequence_from(app: &mut FilmcraftApp, items: &[ItemId]) {
    let Some((first, rest)) = items.split_first() else { return };
    if let Err(e) = app.session.execute("file.newSequence", json!({"fromItem": first.0})) {
        fail(app, e);
        return;
    }
    let end = |app: &FilmcraftApp| app.session.active_sequence().map_or(Tick::ZERO, |q| q.duration());
    for item in rest {
        let params = json!({"item": item.0, "time": end(app).0, "insert": false});
        if let Err(e) = app.session.execute("timeline.place", params) {
            fail(app, e);
        }
    }
}
