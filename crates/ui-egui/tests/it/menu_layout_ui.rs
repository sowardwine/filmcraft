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
    let timeline_rows = rows(&mut d, "panel.menu.Timeline.");
    // the whole menu, not the four rows a sliver-tall area would show behind a scrollbar
    assert!(timeline_rows.len() >= 9, "the panel menu shows all its rows: {timeline_rows:?}");
    // the rows are one run down the level: no row sits on another and none is missing
    let mut tops: Vec<f32> = timeline_rows.iter().map(|(_, r)| r[1]).collect();
    tops.sort_by(|a, b| a.partial_cmp(b).unwrap());
    assert!(tops.windows(2).all(|w| w[1] > w[0]), "the rows are stacked: {tops:?}");
    for (id, r) in &timeline_rows {
        assert!(r[2] <= filmcraft_ui_egui::menus::ROW_MAX_WIDTH + 1.0, "{id} is {} wide", r[2]);
    }
    // the menu's viewport is the window's height, not the panel's: the Project menu is taller than
    // its panel and used to be cut off at the panel's bottom edge
    let mut d = Driver::demo();
    d.click("panel.menu.Project");
    d.frames(3);
    let scroll = rows(&mut d, "panel.menu.scroll");
    assert!(scroll.len() == 1, "the panel menu has a viewport: {scroll:?}");
    let height = scroll[0].1[3];
    assert!(height > 500.0, "the Project's menu keeps the window's height: {height}");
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
