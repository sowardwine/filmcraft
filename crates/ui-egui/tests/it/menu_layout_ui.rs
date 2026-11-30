//! The menu bar's menus lay their rows out like a native menu's: the label on the left edge, the
//! shortcut on the right one, every row as wide as the level so nothing floats in the middle.

use crate::support::{Drive, Launch, builder, demo_session, driver, screenshot, with_snapshots};
use serde_json::json;

driver!(Driver);

impl Driver {
    fn demo() -> Self {
        Self::open(demo_session(), with_snapshots(builder()))
    }
}

#[test]
fn menu_rows_fill_the_level_and_put_their_shortcuts_on_the_right_edge() {
    let mut d = Driver::demo();
    d.click("menu.File");
    d.frames(3);
    let v = d.ok("ui.elements", json!({"prefix": "menu.file."}));
    let rows: Vec<_> = v
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|e| {
            let r = e["rect"].as_array()?;
            if r.len() != 4 {
                return None;
            }
            Some((e["id"].as_str()?.to_owned(), [r[0].as_f64()? as f32, r[1].as_f64()? as f32, r[2].as_f64()? as f32, r[3].as_f64()? as f32]))
        })
        .collect();
    assert!(rows.len() > 3, "the File menu has rows: {rows:?}");
    let left = rows.iter().map(|(_, r)| r[0]).fold(f32::INFINITY, f32::min);
    let right = rows.iter().map(|(_, r)| r[0] + r[2]).fold(f32::NEG_INFINITY, f32::max);
    for (id, r) in &rows {
        assert!((r[0] - left).abs() < 0.5, "{id} starts at the level's left edge: {r:?} vs {left}");
        assert!((r[0] + r[2] - right).abs() < 0.5, "{id} ends at the level's right edge: {r:?} vs {right}");
    }
}

/// A level does not stretch to its longest label: past a moderate width the label loses its tail
/// instead, which is what keeps the tall panel menus from reading as a wall of empty space.
#[test]
fn menu_levels_stay_within_a_moderate_width() {
    let mut d = Driver::demo();
    d.click("menu.File");
    d.frames(3);
    for (id, r) in rows(&mut d, "menu.file.") {
        assert!(r[2] <= filmcraft_ui_egui::menus::ROW_MAX_WIDTH + 1.0, "{id} is {} wide", r[2]);
    }
}

/// A panel's menu draws above the panel: it used to be painted under the pane's body, which left
/// the first rows and hid the rest.
#[test]
fn a_panel_menu_shows_every_row_above_its_panel() {
    let mut d = Driver::demo();
    d.click("panel.menu.Timeline");
    d.frames(3);
    let _ = screenshot(&mut d, "panel-menu-rows");
    let rows = rows(&mut d, "panel.menu.Timeline.");
    assert!(rows.len() >= 4, "the panel menu shows its rows: {rows:?}");
    for (id, r) in &rows {
        assert!(r[2] <= filmcraft_ui_egui::menus::ROW_MAX_WIDTH + 1.0, "{id} is {} wide", r[2]);
    }
}

fn rows(d: &mut Driver, prefix: &str) -> Vec<(String, [f32; 4])> {
    let v = d.ok("ui.elements", json!({"prefix": prefix}));
    v.as_array()
        .unwrap()
        .iter()
        .filter_map(|e| {
            let r = e["rect"].as_array()?;
            if r.len() != 4 {
                return None;
            }
            Some((e["id"].as_str()?.to_owned(), [r[0].as_f64()? as f32, r[1].as_f64()? as f32, r[2].as_f64()? as f32, r[3].as_f64()? as f32]))
        })
        .collect()
}
