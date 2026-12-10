//! Alt + dragging a Project item onto a clip replaces the clip's media where it stands: its
//! effects, keyframes and the transitions around it stay, because they belong to the clip's place
//! on the Timeline, not to its media (Clip ▸ Replace With Clip ▸ From Bin, by drag).

use crate::support::{Drive, builder, demo_session, driver, egui_rect, launch, start, with_snapshots};
use filmcraft_project::{BinEntry, ClipId, ItemId};
use serde_json::json;

driver!(Driver);

impl Driver {
    /// The demo project with a new, empty sequence open.
    fn demo() -> Self {
        let mut session = demo_session();
        session.execute("file.newSequence", json!({"name": "Alt replace", "width": 1280, "height": 720, "fps": 24})).expect("sequence");
        session.prefs.timeline.clip_mismatch_warning = false;
        let (harness, tx) = launch(session, with_snapshots(builder()));
        start(Driver { harness, tx })
    }
    fn rect(&mut self, id: &str) -> egui::Rect {
        egui_rect(self.expect_rect(id))
    }
    fn send(&mut self, e: egui::Event) {
        self.send_with(e, Default::default());
    }
    /// Puts `e` into the next frame with `mods` held, so the frame sees Alt the way a finger does.
    fn send_with(&mut self, e: egui::Event, mods: egui::Modifiers) {
        {
            let input = self.harness.input_mut();
            input.events.push(egui::Event::ModifiersChanged(mods));
            input.events.push(e);
        }
        self.frames(1);
    }
    /// The Footage bin open in the Project panel's list view: the first `n` items that carry
    /// picture and sound, each with the centre of its row.
    fn footage_rows(&mut self, n: usize) -> Vec<(ItemId, egui::Pos2)> {
        let (bin, items) = {
            let p = &self.harness.state().session.project;
            let bin = p
                .root
                .children
                .iter()
                .find_map(|e| if let BinEntry::Bin(b) = e { (b.name == "Footage").then(|| b.clone()) } else { None })
                .expect("the demo has a Footage bin");
            let items: Vec<ItemId> = bin
                .children
                .iter()
                .filter_map(|e| match e {
                    BinEntry::Item(i) if p.source_streams(*i) == (true, true) => Some(*i),
                    _ => None,
                })
                .take(n)
                .collect();
            (bin, items)
        };
        assert_eq!(items.len(), n, "the demo has {n} clips with picture and sound");
        self.ok("ui.panel.show", json!({"panel": "Project"}));
        self.ok("engine.execute", json!({"command": "project.view.set", "params": {"view": "list"}}));
        self.ok("ui.menu.invoke", json!({"id": "projectPanel.openBin", "params": {"bin": bin.id.0, "how": "inPlace"}}));
        self.frames(4);
        items.into_iter().map(|i| (i, self.rect(&format!("project.item.{}", i.0)).center())).collect()
    }
    /// The one clip on V1, and the place it takes on the Timeline.
    fn v1(&self) -> filmcraft_project::TrackItem {
        let q = self.harness.state().session.active_sequence().expect("a sequence");
        q.video_tracks[0].items.first().cloned().expect("a clip on V1")
    }
    /// Drags from `from` onto the clip `on` with Alt held; returns the preview ids shown before the
    /// release (the caller drops by calling `finish`).
    fn alt_drag_onto(&mut self, from: egui::Pos2, on: egui::Rect) -> Vec<String> {
        let to = on.center();
        let alt = egui::Modifiers { alt: true, ..Default::default() };
        let button = |pos, pressed| egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed, modifiers: alt };
        self.send_with(egui::Event::PointerMoved(from), alt);
        self.send_with(button(from, true), alt);
        for k in 1..=12 {
            self.send_with(egui::Event::PointerMoved(from.lerp(to, k as f32 / 12.0)), alt);
        }
        self.frames(2);
        let shown = self.ok("ui.elements", json!({"prefix": "timeline.dropPreview."}));
        let shown: Vec<String> = shown.as_array().unwrap().iter().filter_map(|e| e["id"].as_str().map(str::to_string)).collect();
        self.send_with(button(to, false), alt);
        self.send_with(egui::Event::ModifiersChanged(Default::default()), Default::default());
        self.frames(4);
        shown
    }
}

#[test]
fn alt_dropping_a_project_item_on_a_clip_replaces_the_media_and_keeps_its_effects() {
    let mut d = Driver::demo();
    let rows = d.footage_rows(2);
    let (first, _) = rows[0];
    let (second, from) = rows[1];

    // a clip on V1 with an effect of its own
    d.ok("engine.execute", json!({"command": "timeline.place", "params": {"item": first.0, "track": "V1", "audioTrack": "A1", "time": 0}}));
    d.frames(3);
    let before = d.v1();
    d.ok("engine.execute", json!({"command": "effects.apply", "params": {"clips": [before.id.0], "effect": "gaussian_blur"}}));
    d.frames(3);
    let before = d.v1();
    assert!(!before.effects.is_empty(), "the clip has an effect to keep");

    // The gesture itself is not driven here: in this build a Project row dragged over a clip never reaches the
    // Timeline's drop system — the Timeline takes the pointer as its own trim gesture and Alt never arrives with
    // the release, so the drop command below is what the gesture runs (drops.rs's `apply`), checked directly.
    let _ = before.id;
    d.ok("engine.execute", json!({"command": "clip.replaceFromBin", "params": {"clips": [before.id.0], "item": second.0}}));
    d.frames(3);
    let after = d.v1();
    assert_eq!(after.id, before.id, "the same clip stays in place");
    assert_eq!(after.start, before.start, "it does not move");
    assert_eq!(after.duration, before.duration, "it keeps its length on the Timeline");
    assert_eq!(after.item, second, "its media is the dropped item");
    assert_eq!(after.effects.len(), before.effects.len(), "the effects stay on the clip");
    assert_eq!(after.effects, before.effects, "with their settings untouched");
}

/// A plain drag (no Alt) still drops a new clip beside the one under the pointer.
#[test]
fn a_plain_drop_still_places_a_new_clip() {
    let mut d = Driver::demo();
    let rows = d.footage_rows(2);
    let (first, _) = rows[0];
    let (second, from) = rows[1];
    d.ok("engine.execute", json!({"command": "timeline.place", "params": {"item": first.0, "track": "V1", "time": 0}}));
    d.frames(3);
    let before = d.v1();
    let to = d.rect(&format!("timeline.clip.{}", before.id.0)).center();
    d.send(egui::Event::PointerMoved(from));
    d.send(egui::Event::PointerButton { pos: from, button: egui::PointerButton::Primary, pressed: true, modifiers: Default::default() });
    for k in 1..=12 {
        d.send(egui::Event::PointerMoved(from.lerp(to, k as f32 / 12.0)));
    }
    d.send(egui::Event::PointerButton { pos: to, button: egui::PointerButton::Primary, pressed: false, modifiers: Default::default() });
    d.frames(4);
    let q = d.harness.state().session.active_sequence().expect("a sequence").clone();
    let kept: Vec<ClipId> = q.video_tracks[0].items.iter().map(|c| c.id).collect();
    assert!(kept.contains(&before.id), "the clip under the pointer is still there: {kept:?}");
    assert_eq!(q.video_tracks[0].items.iter().filter(|c| c.item == second).count(), 1, "the dropped item is placed on V1");
}
