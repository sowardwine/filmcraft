//! The Captions tab: the caption list with editable times and text, the tool bar, the track choice, the
//! empty state and the track style strip.

use super::{FilmcraftApp, Rect, Value, json, run};
use craft::behavior::{DisplayOrder, EditEvent, IconId, ItemSource, Selection, SelectionChange};
use craft::font_catalog::Catalog;
use craft::font_manager::picker::FontPicker;
use craft::timeline::{TimeFormat, ui::TimecodeField};
use craft::ui::bars::{Bar, BarItem, BarItems, BarKind};
use craft::ui::buttons::ToggleButton;
use craft::ui::contract::{Bind, CollectionEvent, Entry, Pad, Props as _, Show as _, ShowCollection as _, ShowContainer as _};
use craft::ui::display::Text;
use craft::ui::layout_components::Stack;
use craft::ui::list::{LeadAlign, LeadColumn, List, ListRow, RowEvent};
use craft::ui::pickers::Select;
use craft::ui::primitives::IconSpec;
use craft::ui::style::SurfaceKind;
use craft::ui::text::{FieldLook, TextField};
use filmcraft_project::{CaptionAlign, CaptionAnchor, CaptionFormat};

/// Shows the track font picker and returns a committed family.
pub(super) fn font_picker(ui: &mut egui::Ui, font: &str, settings: &mut craft::font_manager::picker::FontPickerSettings) -> Option<String> {
    FontPicker::new(tl!("Caption font"), Bind::given(font.to_owned()), Catalog::global())
        .automation_key("text.captions.style.font")
        .settings(Bind::bound(settings))
        .show(ui)
        .picked
}

#[derive(Clone, Debug, PartialEq)]
enum TrackPick {
    Track(filmcraft_project::TrackId),
    New(CaptionFormat),
}

fn format_label(format: CaptionFormat) -> &'static str {
    match format {
        CaptionFormat::Subtitle => tl!("Subtitle"),
        CaptionFormat::Cea608 => tl!("CEA-608"),
        CaptionFormat::Cea708 => tl!("CEA-708"),
        CaptionFormat::Teletext => tl!("Teletext"),
    }
}

struct CaptionRows<'a>(&'a [filmcraft_project::Caption]);

impl DisplayOrder<filmcraft_project::ClipId> for CaptionRows<'_> {
    fn len(&self) -> usize {
        self.0.len()
    }
    fn key(&self, at: usize) -> filmcraft_project::ClipId {
        self.0[at].id
    }
    fn index_of(&self, key: &filmcraft_project::ClipId) -> Option<usize> {
        self.0.iter().position(|caption| caption.id == *key)
    }
}
impl ItemSource<filmcraft_project::ClipId> for CaptionRows<'_> {}

pub(super) fn show(app: &mut FilmcraftApp, ui: &mut egui::Ui, rect: Rect) {
    let project = app.session.project.clone();
    let Some(seq) = app.session.state.active_sequence.and_then(|id| project.sequence(id)) else {
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(rect));
        crate::panels::empty_state(tl!("Open a sequence to work with captions")).show(&mut child);
        return;
    };
    if seq.caption_tracks.is_empty() {
        use craft::behavior::IconId;
        use craft::ui::notices::{NoticeAction, NoticeIcon};
        use craft::ui::primitives::IconSpec;

        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(rect));
        let notice = crate::panels::empty_state(tl!("Create a caption track or import a caption file."))
            .icon(NoticeIcon::Custom(IconSpec::svg(IconId::new("captions"))))
            .title(tl!("Add captions"))
            .action(NoticeAction::command("captions.newTrack").part("newTrack"))
            .action(NoticeAction::command("captions.import").part("import"))
            .automation_key("text.captions");
        crate::panels::show_feature_empty_state(notice, &mut child);
        return;
    }
    let rate = seq.settings.frame_rate;
    let df = seq.settings.drop_frame;
    // the track shown: the one picked in the track list, else the one holding the first selected caption, else C1
    let sel = app.session.state.caption_selection.clone();
    let track_idx = sel.first().and_then(|c| seq.caption_tracks.iter().position(|tr| tr.caption(*c).is_some())).unwrap_or(0);
    let track_idx = app.ui.caption_track.and_then(|id| seq.caption_tracks.iter().position(|track| track.id == id)).unwrap_or(track_idx);
    let track = &seq.caption_tracks[track_idx];

    let ph = app.session.playhead();
    let armed = app.ui.eyedropper.as_ref();
    let styles = StyleMenu {
        presets: app.session.caption_style_presets.all().iter().map(|preset| preset.name.clone()).collect(),
        can_paste: app.session.caption_style_clipboard.is_some(),
        eyedropper: armed.and_then(|armed| armed.caption),
        eyedropper_field: armed.and_then(|armed| armed.caption_field.clone()),
    };
    let mut footer_actions = Vec::<(String, Value)>::new();
    let mut actions = Vec::<(String, Value)>::new();
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(rect));
    Stack::new()
        .fill()
        .footer(|ui, _| {
            Stack::new()
                .fill_width()
                .room_height(rect.height() * 0.5)
                .scroll(craft::ui::contract::Scroll::vertical())
                .show(ui, |ui, _| style_strip(ui, track, &styles, &mut footer_actions, &mut app.ui.font_picker));
        })
        .show(&mut child, |ui, _| {
            Bar::new(tl!("Caption tools"), BarKind::Tool).show(ui, |ui, _| {
                TextField::search(tl!("Search captions"), Bind::bound(&mut app.ui.caption_search))
                    .placeholder(tl!("Search"))
                    // Production's search was about 150 px wide, so the tools beside the track picker kept their room.
                    .width_chars(16)
                    .doc_key(craft::behavior::DocKey::new("filmcraft.find-text"))
                    .automation_key("text.captions.search")
                    .show(ui);
                let mut entries: Vec<Entry<TrackPick>> = seq
                    .caption_tracks
                    .iter()
                    .enumerate()
                    // Production named a track by its place and name, without its format.
                    .map(|(i, tr)| Entry::new(TrackPick::Track(tr.id), format!("C{} · {}", i + 1, tr.name)))
                    .collect();
                entries.push(Entry::separator());
                entries.extend(
                    CaptionFormat::ALL.into_iter().map(|format| Entry::new(TrackPick::New(format), tlf!("New {format} track", format = format_label(format)))),
                );
                if let Some(picked) =
                    Select::new(tl!("Caption track"), Bind::given(TrackPick::Track(track.id)), &entries).automation_key("text.captions.track").show(ui).value()
                {
                    match picked {
                        TrackPick::Track(id) => app.ui.caption_track = Some(*id),
                        TrackPick::New(format) => actions.push(("captions.newTrack".into(), json!({"format": format.label()}))),
                    }
                }
                let under = track.caption_at(ph).filter(|c| c.start < ph).map(|c| c.id);
                let tools = [
                    ("captions.add", "text.captions.add", track.caption_at(ph).is_none(), json!({"track": track.id.0})),
                    ("captions.split", "text.captions.split", under.is_some(), json!({"caption": under.map(|c| c.0), "time": ph.0})),
                    ("captions.merge", "text.captions.merge", sel.len() > 1, json!({})),
                    ("captions.delete", "text.captions.delete", !sel.is_empty(), json!({})),
                    ("captions.export", "text.captions.export", !track.captions.is_empty(), json!({"track": track.id.0})),
                ];
                let items = tools
                    .into_iter()
                    .enumerate()
                    .map(|(section, (command, key, enabled, params))| {
                        BarItem::new(craft::keymap::CommandRef::with_params(command, params)).section(section as u16).automation_key(key).enabled(enabled)
                    })
                    .collect();
                BarItems::new(items).label(tl!("Caption tools")).show(ui);
            });
            // Find results sit on their own row under the tool bar: every control carries its automation key from the
            // command it runs or the field it edits, so scripted use reaches them the way a click does.
            ui.horizontal(|ui| {
                let find = app.ui.caption_search.clone();
                let with = app.ui.caption_replace.clone();
                let hits = !find.is_empty();
                BarItems::new(vec![
                    BarItem::new(craft::keymap::CommandRef::with_params("captions.findPrevious", json!({"find": find.clone()})))
                        .label(tl!("Previous Caption Match"))
                        .automation_key("text.captions.findPrevious")
                        .enabled(hits),
                    BarItem::new(craft::keymap::CommandRef::with_params("captions.findNext", json!({"find": find.clone()})))
                        .label(tl!("Next Caption Match"))
                        .automation_key("text.captions.findNext")
                        .enabled(hits),
                ])
                .label(tl!("Find Captions"))
                .show(ui);
                TextField::new(tl!("Replace with"), Bind::bound(&mut app.ui.caption_replace))
                    .width_chars(14)
                    .automation_key("text.captions.replaceWith")
                    .show(ui);
                BarItems::new(vec![
                    BarItem::new(craft::keymap::CommandRef::with_params(
                        "captions.replaceText",
                        json!({"find": find.clone(), "replace": with.clone(), "case_sensitive": false, "only_selected": true}),
                    ))
                    .label(tl!("Replace in Selection"))
                    .automation_key("text.captions.replaceSelected")
                    .enabled(hits),
                    BarItem::new(craft::keymap::CommandRef::with_params(
                        "captions.replaceText",
                        json!({"find": find, "replace": with, "case_sensitive": false}),
                    ))
                    .label(tl!("Replace All Captions"))
                    .automation_key("text.captions.replaceAll")
                    .enabled(hits),
                ])
                .label(tl!("Replace Captions"))
                .show(ui);
            });
            let current = track.caption_at(ph).map(|c| c.id);
            if current.is_none() {
                app.ui.caption_followed = None;
            }
            // An explicit ask — a find step, or a click on a caption block in the timeline — wins outright: it scrolls
            // even while a text field holds the keyboard focus, which is what made the same click scroll only
            // sometimes. Following the playhead stays quiet while someone is typing.
            let asked = app.ui.caption_reveal.take().map(filmcraft_project::ClipId);
            let reveal = match asked {
                Some(id) => {
                    app.ui.caption_followed = Some(id);
                    Some(id)
                }
                None => {
                    let follow = current.filter(|id| app.ui.caption_followed != Some(*id) && !crate::framework::field_focused(ui.ctx(), None));
                    if let Some(id) = follow {
                        app.ui.caption_followed = Some(id);
                    }
                    follow
                }
            };
            let picked = Selection::new(sel.clone(), sel.last().copied(), sel.first().copied());
            let pending = std::rc::Rc::new(std::cell::RefCell::new(Vec::<(String, Value)>::new()));
            let search = &app.ui.caption_search;
            // The rows sit in a sunken well under the toolbar, as production set them apart from the panel (as the
            // Graphics and Transcript tabs do). The list is built in the well's body, so each run of the body shows
            // the whole list, its reveal included.
            let mut shown = None;
            Stack::new().fill().surface(SurfaceKind::Sunken).pad(Pad::Control).show(ui, |ui, _| {
                let mut list = List::new(tl!("Captions"))
                    // Production set the captions on one well and lifted every second caption on a band (row 1780).
                    .striped(true)
                    .selection(Bind::given(picked.clone()))
                    .current(current)
                    .empty(if search.is_empty() { tl!("No captions on this track. Press + to add one at the playhead.") } else { tl!("No matching captions.") })
                    .filter(search, |id| {
                        track.caption(*id).map(|c| vec![c.text.clone().into(), c.speaker.clone().unwrap_or_default().into()]).unwrap_or_default()
                    });
                if let Some(id) = reveal {
                    list = list.reveal(id);
                }
                shown = Some(list.show_items(ui, &CaptionRows(&track.captions), &mut |id, cx| {
                    let Some((index, c)) = track.captions.iter().enumerate().find(|(_, caption)| caption.id == *id) else {
                        return ListRow::new("");
                    };
                    // The number heads the caption's stack of times, and the text stands at the row's top beside it.
                    let mut lead = LeadColumn::new("00:00:00:00").align(LeadAlign::Top).text(format!("{}", index + 1));
                    for (edge, label, val) in [("in", tl!("Caption in"), c.start), ("out", tl!("Caption out"), c.end())] {
                        let actions = pending.clone();
                        let caption = c.id;
                        let field = TimecodeField::new(label, Bind::given(val), TimeFormat::timecode(rate).drop_frame(df))
                            // Production framed each time in a small box of its own.
                            .automation_key(format!("text.captions.{}.{edge}", c.id.0));
                        lead = lead.field(field, move |out| {
                            for event in &out.events {
                                if let EditEvent::Commit { after, .. } | EditEvent::Set { after, .. } = event
                                    && *after != val
                                {
                                    let key = if edge == "in" { "startTime" } else { "endTime" };
                                    actions.borrow_mut().push(("captions.setTimes".into(), json!({"caption": caption.0, key: after.0})));
                                }
                            }
                        });
                    }
                    let actions = pending.clone();
                    let caption = c.id;
                    let selected = sel.contains(&caption);
                    let original = c.text.clone();
                    let field = TextField::new(tl!("Caption text"), Bind::given(original.clone()))
                        .lines(1)
                        .max_lines(8)
                        .look(FieldLook::Inline)
                        .automation_key(format!("text.captions.{}.text", c.id.0));
                    let mut row = ListRow::new(c.text.clone())
                        .state(cx.row.clone())
                        .lead_column(lead)
                        .lead_key(format!("text.captions.{}.goto", c.id.0))
                        .automation_key(format!("text.captions.{}.row", c.id.0))
                        .label_field(field, move |out| {
                            if out.response.gained_focus() && !selected {
                                actions.borrow_mut().push(("captions.select".into(), json!({"captions": [caption.0]})));
                            }
                            for event in &out.events {
                                if let EditEvent::Commit { after, .. } | EditEvent::Set { after, .. } = event
                                    && *after != original
                                {
                                    actions.borrow_mut().push(("captions.setText".into(), json!({"caption": caption.0, "text": after})));
                                }
                            }
                        });
                    if let Some(speaker) = &c.speaker {
                        row = row.lines(speaker.clone());
                    }
                    row
                }));
            });
            let Some(output) = shown else { return };
            let lead_clicked = output.events.iter().any(|event| matches!(event, CollectionEvent::Item(_, RowEvent::LeadClicked { .. })));
            for event in output.events {
                match event {
                    CollectionEvent::Selection { .. } if lead_clicked => {}
                    CollectionEvent::Selection { change: SelectionChange::Set(ids), .. } => {
                        actions.push(("captions.select".into(), json!({"captions": ids.iter().map(|id| id.0).collect::<Vec<_>>() })));
                    }
                    CollectionEvent::Selection { change: SelectionChange::Toggle(id), .. } => {
                        let mut ids = sel.clone();
                        if let Some(at) = ids.iter().position(|selected| *selected == id) {
                            ids.remove(at);
                        } else {
                            ids.push(id);
                        }
                        actions.push(("captions.select".into(), json!({"captions": ids.iter().map(|id| id.0).collect::<Vec<_>>() })));
                    }
                    CollectionEvent::Selection { change: SelectionChange::Clear, .. } => {
                        actions.push(("captions.select".into(), json!({"captions": []})));
                    }
                    CollectionEvent::Item(id, RowEvent::LeadClicked { mods, .. }) => {
                        if mods.cmd || mods.shift {
                            actions.push(("captions.select".into(), json!({"captions": [id.0], "add": true})));
                        } else {
                            actions.push(("captions.goTo".into(), json!({"caption": id.0})));
                        }
                    }
                    _ => {}
                }
            }
            actions.extend(pending.borrow_mut().drain(..));
        });
    actions.extend(footer_actions);
    let (special, actions): (Vec<_>, Vec<_>) = actions.into_iter().partition(|(cmd, _)| cmd == OPEN_PRESET_SAVE || cmd == OPEN_CAPTION_EYEDROPPER);
    for (cmd, p) in special {
        if cmd == OPEN_PRESET_SAVE {
            open_preset_save(app, ui.ctx(), p["track"].as_u64().unwrap_or_default());
        } else if p["arm"].as_bool().unwrap_or(false) {
            let track = p["track"].as_u64().unwrap_or_default();
            let field = p.get("field").and_then(Value::as_str).map(str::to_owned);
            let target = crate::state::Eyedropper {
                caption: Some(track),
                caption_field: field,
                graphic_layer: None,
                graphic_char_key: None,
                graphic_range: None,
                template_control: None,
                clip: 0,
                effect: 0,
                param: String::new(),
                mask: None,
            };
            crate::panels::eyedropper::arm(app, target);
        } else {
            crate::panels::eyedropper::disarm(app);
        }
    }
    run(app, ui, actions);
}

/// The style strip's own action: open the Save Caption Style Preset form for a track.
const OPEN_PRESET_SAVE: &str = "text.captions.stylePreset.openSave";

/// The style strip's own action: arm or disarm the eyedropper for the track's text colour.
const OPEN_CAPTION_EYEDROPPER: &str = "text.captions.style.color.eyedropper.toggle";

/// What the style strip's Style menu lists: the saved presets, and whether a copied track style can be pasted.
struct StyleMenu {
    presets: Vec<String>,
    can_paste: bool,
    /// The caption track an armed eyedropper fills, so the strip shows its button lit.
    eyedropper: Option<u64>,
    /// The caption style colour the armed eyedropper fills (`None` is the text colour).
    eyedropper_field: Option<String>,
}

/// The Save Caption Style Preset form, bound to the track it was opened for: picking another track meanwhile does not
/// change what it saves. Automation keys `text.captions.style.preset.name`, `.ok`, `.cancel`.
fn open_preset_save(app: &mut FilmcraftApp, ctx: &egui::Context, track: u64) {
    use crate::panels::command_forms::{self, Accepted, ActionDone, FormOwner};
    use craft::ui::patterns::form_dialogs::{DialogFields, HostedParamDialog, Param, ParamDialog, ParamKind, ParamResult};

    /// The track the form saves, in the document (`Session::document_epoch`) it was opened in: another project opened
    /// meanwhile closes the form, even one with a caption track of the same id.
    struct SavePreset {
        track: u64,
        epoch: u64,
    }
    impl FormOwner for SavePreset {
        fn each_pass(&mut self, app: &mut FilmcraftApp, _: &egui::Context, _: &mut HostedParamDialog) -> ActionDone {
            if app.session.document_epoch == self.epoch { ActionDone::Stay } else { ActionDone::Close }
        }
        fn accept(&mut self, app: &mut FilmcraftApp, _: &egui::Context, result: &ParamResult) -> Accepted {
            if app.session.document_epoch != self.epoch {
                return Accepted::Close;
            }
            let name = result.fields.text("name").unwrap_or_default().trim().to_owned();
            if name.is_empty() {
                return Accepted::Refused(tl!("Name the preset").into());
            }
            match app.session.execute("captions.stylePreset.save", json!({"track": self.track, "name": name})) {
                Ok(_) => Accepted::Close,
                Err(e) => Accepted::Refused(e.to_string()),
            }
        }
    }
    let form = HostedParamDialog::new(ctx, "text.captions.style.preset", DialogFields::new(), |_| {
        ParamDialog::new("text.captions.style.preset", tl!("Save Caption Style Preset"), vec![Param::new("name", tl!("Preset name"), ParamKind::text(""))])
            .ok_label(tl!("Save").into())
    });
    if let Err(e) = command_forms::open(app, ctx, form, Box::new(SavePreset { track, epoch: app.session.document_epoch })) {
        app.ui.status = e;
    }
}

/// The Style menu: copy and paste a track's style, save it as a preset, and apply or delete a saved preset.
fn style_menu(ui: &mut egui::Ui, tr: &filmcraft_project::CaptionTrack, menu: &StyleMenu, actions: &mut Vec<(String, Value)>) {
    use craft::ui::buttons::Button;
    use craft::ui::contract::Trigger;
    use craft::ui::menu::{Menu, MenuItem};

    let track = tr.id.0;
    let opener = Button::new(tl!("Style")).tooltip(tl!("Caption style actions and presets")).automation_key("text.captions.style.menu").show(ui);
    Menu::new(tl!("Caption style actions and presets")).opened_by(&opener.response, Trigger::Click).show(ui, |ui, _| {
        if MenuItem::new(tl!("Copy Track Style")).automation_key("text.captions.style.copy").show(ui).ran {
            actions.push(("captions.copyStyle".into(), json!({"track": track})));
        }
        if MenuItem::new(tl!("Paste Track Style")).enabled(menu.can_paste).automation_key("text.captions.style.paste").show(ui).ran {
            actions.push(("captions.pasteStyle".into(), json!({"track": track})));
        }
        craft::ui::display::Divider::horizontal().show(ui);
        if MenuItem::new(tl!("Save Current Style as Preset…")).automation_key("text.captions.style.preset.openSave").show(ui).ran {
            actions.push((OPEN_PRESET_SAVE.into(), json!({"track": track})));
        }
        if !menu.presets.is_empty() {
            craft::ui::display::Divider::horizontal().show(ui);
            for (index, name) in menu.presets.iter().enumerate() {
                if MenuItem::new(name.clone()).automation_key(format!("text.captions.style.preset.{index}.apply")).show(ui).ran {
                    actions.push(("captions.stylePreset.apply".into(), json!({"track": track, "name": name})));
                }
            }
            Menu::submenu_row(ui, tl!("Delete Preset"), |ui, _| {
                for (index, name) in menu.presets.iter().enumerate() {
                    if MenuItem::new(name.clone()).automation_key(format!("text.captions.style.preset.{index}.delete")).show(ui).ran {
                        actions.push(("captions.stylePreset.delete".into(), json!({"name": name})));
                    }
                }
            });
        }
    });
}

/// The track style controls, wrapping at the width of the panel.
fn style_strip(
    ui: &mut egui::Ui,
    tr: &filmcraft_project::CaptionTrack,
    menu: &StyleMenu,
    actions: &mut Vec<(String, Value)>,
    settings: &mut craft::font_manager::picker::FontPickerSettings,
) {
    let st = &tr.style;
    Bar::new(tl!("Caption style"), BarKind::Options).wrap().show(ui, |ui, _| {
        style_menu(ui, tr, menu, actions);
        if let Some(font) = font_picker(ui, &st.font, settings) {
            actions.push(("captions.setStyle".into(), json!({"track": tr.id.0, "font": font})));
        }
        let styles: Vec<Entry<String>> = Catalog::global().styles(&st.font).into_iter().map(|face| Entry::new(face.style.clone(), face.style)).collect();
        if let Some(style) =
            Select::new(tl!("Caption font style"), Bind::given(st.font_style.clone()), &styles).automation_key("text.captions.style.fontStyle").show(ui).value()
        {
            actions.push(("captions.setStyle".into(), json!({"track": tr.id.0, "fontStyle": style})));
        }
        let size = craft::ui::text::NumberField::new(tl!("Caption size"), Bind::given(Some(f64::from(st.size))))
            .range(8.0..=200.0)
            // production's size dragged half a pixel per point
            .scrub_step(0.5)
            // Production wrote the size with one decimal ("54.0 px").
            .fixed_decimals(1)
            .unit("px")
            .automation_key("text.captions.style.size")
            .select_on_focus()
            .show(ui);
        for event in &size.events {
            // a drag back to where it started is no edit (#5479)
            if let EditEvent::Commit { after: Some(after), .. } | EditEvent::Set { after: Some(after), .. } = event
                && after.is_finite()
                && *after != f64::from(st.size)
            {
                actions.push(("captions.setStyle".into(), json!({"track": tr.id.0, "size": after})));
            }
        }
        let [r, g, b, _] = st.color;
        let color = craft::theme::Srgba::rgb(f32::from(r) / 255.0, f32::from(g) / 255.0, f32::from(b) / 255.0);
        let picked = craft::color_ui::ui::ColorPopover::new(tl!("Text colour"), Bind::given(craft::color_ui::ui::PickedColor::rgb(color)))
            .automation_key("text.captions.style.color")
            .picker(|picker| picker.automation_key("text.captions.style.color.picker"))
            .show(ui);
        for event in &picked.events {
            if let EditEvent::Commit { after, .. } | EditEvent::Set { after, .. } = event {
                let [r, g, b, _] = after.color.to_rgba().0;
                actions.push(("captions.setStyle".into(), json!({"track": tr.id.0, "color": [r, g, b, st.color[3]]})));
            }
        }
        eyedropper_toggle(ui, tr.id.0, "color", menu, actions);
        let bg = craft::ui::choice::Checkbox::new(Bind::given(st.background)).label(tl!("Box")).automation_key("text.captions.style.background").show(ui);
        for event in &bg.events {
            if let EditEvent::Commit { after, .. } | EditEvent::Set { after, .. } = event {
                actions.push(("captions.setStyle".into(), json!({"track": tr.id.0, "background": after})));
            }
        }
        outline_controls(ui, tr, menu, actions);
        shadow_controls(ui, tr, menu, actions);
        offset_controls(ui, tr, actions);
        // Production's strip: a caption before each group, its segments by their letters, the full word as each
        // segment's hover text and description.
        let aligns = [
            Entry::new(CaptionAlign::Left, tl!("L")).description(tl!("Align left")).full_key("text.captions.style.align.left"),
            Entry::new(CaptionAlign::Center, tl!("C")).description(tl!("Align center")).full_key("text.captions.style.align.center"),
            Entry::new(CaptionAlign::Right, tl!("R")).description(tl!("Align right")).full_key("text.captions.style.align.right"),
        ];
        Text::new(tl!("Align")).show(ui);
        let align = craft::ui::choice::Segmented::new(tl!("Align"), Bind::given(st.align), &aligns).show(ui);
        for event in &align.events {
            if let EditEvent::Commit { after, .. } | EditEvent::Set { after, .. } = event {
                let name = match after {
                    CaptionAlign::Left => "left",
                    CaptionAlign::Center => "center",
                    CaptionAlign::Right => "right",
                };
                actions.push(("captions.setStyle".into(), json!({"track": tr.id.0, "align": name})));
            }
        }
        let anchors = [
            Entry::new(CaptionAnchor::Top, tl!("T")).description(tl!("Position: top")).full_key("text.captions.style.anchor.top"),
            Entry::new(CaptionAnchor::Middle, tl!("M")).description(tl!("Position: middle")).full_key("text.captions.style.anchor.middle"),
            Entry::new(CaptionAnchor::Bottom, tl!("B")).description(tl!("Position: bottom")).full_key("text.captions.style.anchor.bottom"),
        ];
        Text::new(tl!("Position")).show(ui);
        let anchor = craft::ui::choice::Segmented::new(tl!("Position"), Bind::given(st.anchor), &anchors).show(ui);
        for event in &anchor.events {
            if let EditEvent::Commit { after, .. } | EditEvent::Set { after, .. } = event {
                let name = match after {
                    CaptionAnchor::Top => "top",
                    CaptionAnchor::Middle => "middle",
                    CaptionAnchor::Bottom => "bottom",
                };
                actions.push(("captions.setStyle".into(), json!({"track": tr.id.0, "anchor": name})));
            }
        }
    });
}

/// A caption's shadow: a switch, its offset in pixels on both axes, its softness and its colour. Off writes a zero
/// softness and leaves the offsets alone, so turning it back on restores the last look.
fn shadow_controls(ui: &mut egui::Ui, tr: &filmcraft_project::CaptionTrack, menu: &StyleMenu, actions: &mut Vec<(String, Value)>) {
    const DEFAULT_SOFTNESS: f32 = 6.0;
    let st = &tr.style;
    let track = tr.id.0;
    let on = craft::ui::choice::Checkbox::new(Bind::given(st.shadow)).label(tl!("Shadow")).automation_key("text.captions.style.shadow").show(ui);
    for event in &on.events {
        if let EditEvent::Commit { after, .. } | EditEvent::Set { after, .. } = event {
            let mut params = json!({"track": track, "shadow": after});
            if *after && st.shadow_softness <= 0.0 {
                if let Some(o) = params.as_object_mut() {
                    o.insert("shadowSoftness".into(), json!(DEFAULT_SOFTNESS));
                }
            }
            actions.push(("captions.setStyle".into(), params));
        }
    }
    for (label, key, value, angle) in [
        (tl!("Shadow X"), "text.captions.style.shadowX", st.shadow_offset_x, false),
        (tl!("Shadow Y"), "text.captions.style.shadowY", st.shadow_offset_y, true),
    ] {
        let field = craft::ui::text::NumberField::new(label.clone(), Bind::given(Some(f64::from(value))))
            .range(-80.0..=80.0)
            .scrub_step(0.5)
            .fixed_decimals(1)
            .unit("px")
            .enabled(st.shadow)
            .automation_key(key)
            .select_on_focus()
            .show(ui);
        for event in &field.events {
            if let EditEvent::Commit { after: Some(after), .. } | EditEvent::Set { after: Some(after), .. } = event
                && after.is_finite()
                && (*after - f64::from(value)).abs() > f64::EPSILON
            {
                let params = if angle { json!({"track": track, "shadowOffsetY": after}) } else { json!({"track": track, "shadowOffsetX": after}) };
                actions.push(("captions.setStyle".into(), params));
            }
        }
    }
    let soft = craft::ui::text::NumberField::new(tl!("Shadow softness"), Bind::given(Some(f64::from(st.shadow_softness))))
        .range(0.0..=60.0)
        .scrub_step(0.5)
        .fixed_decimals(1)
        .unit("px")
        .enabled(st.shadow)
        .automation_key("text.captions.style.shadowSoftness")
        .select_on_focus()
        .show(ui);
    for event in &soft.events {
        if let EditEvent::Commit { after: Some(after), .. } | EditEvent::Set { after: Some(after), .. } = event
            && after.is_finite()
        {
            actions.push(("captions.setStyle".into(), json!({"track": track, "shadowSoftness": after})));
        }
    }
    let [r, g, b, a] = st.shadow_color;
    let color = craft::theme::Srgba::rgb(f32::from(r) / 255.0, f32::from(g) / 255.0, f32::from(b) / 255.0);
    let picked = craft::color_ui::ui::ColorPopover::new(tl!("Shadow colour"), Bind::given(craft::color_ui::ui::PickedColor::rgb(color)))
        .automation_key("text.captions.style.shadowColor")
        .picker(|picker| picker.automation_key("text.captions.style.shadowColor.picker"))
        .show(ui);
    for event in &picked.events {
        if let EditEvent::Commit { after, .. } | EditEvent::Set { after, .. } = event {
            let [r, g, b, _] = after.color.to_rgba().0;
            actions.push(("captions.setStyle".into(), json!({"track": track, "shadowColor": [r, g, b, a]})));
        }
    }
    eyedropper_toggle(ui, track, "shadowColor", menu, actions);
}

/// A toggle that arms the eyedropper for one caption style colour (`color`, `shadowColor`, `outlineColor`).
fn eyedropper_toggle(ui: &mut egui::Ui, track: u64, field: &str, menu: &StyleMenu, actions: &mut Vec<(String, Value)>) {
    let armed = menu.eyedropper == Some(track) && menu.eyedropper_field.as_deref() == Some(field);
    let toggle = ToggleButton::new(tl!("Eyedropper (pick a color from the Program monitor)"), Bind::given(armed))
        .icon(IconSpec::svg(IconId::new("eyedropper")))
        .icon_only()
        .automation_key(format!("text.captions.style.{field}.eyedropper"))
        .show(ui);
    if toggle.value().is_some() {
        actions.push((OPEN_CAPTION_EYEDROPPER.into(), json!({"track": track, "field": field, "arm": !armed})));
    }
}

/// A caption nudged from its aligned spot, in percent of the frame: X and Y, so a subtitle can sit clear of a face or
/// a burned-in graphic without changing its alignment.
fn offset_controls(ui: &mut egui::Ui, tr: &filmcraft_project::CaptionTrack, actions: &mut Vec<(String, Value)>) {
    let st = &tr.style;
    let track = tr.id.0;
    for (label, key, param, value) in
        [(tl!("X offset"), "text.captions.style.offsetX", "offsetX", st.offset_x), (tl!("Y offset"), "text.captions.style.offsetY", "offsetY", st.offset_y)]
    {
        let percent = f64::from(value) * 100.0;
        let field = craft::ui::text::NumberField::new(label.clone(), Bind::given(Some(percent)))
            .range(-100.0..=100.0)
            .scrub_step(0.5)
            .fixed_decimals(1)
            .unit("%")
            .automation_key(key)
            .select_on_focus()
            .show(ui);
        for event in &field.events {
            if let EditEvent::Commit { after: Some(after), .. } | EditEvent::Set { after: Some(after), .. } = event
                && after.is_finite()
                && (*after - percent).abs() > f64::EPSILON
            {
                actions.push(("captions.setStyle".into(), json!({"track": track, param: after / 100.0})));
            }
        }
    }
}

/// The track's subtitle outline (#5479): a switch, its width and its colour. Off is an outline of 0; turning it on
/// takes the default width. The width and colour stay shown, greyed out, while the outline is off. A drag on the width
/// is one edit, committed where it ends (the field's gesture: Escape cancels it).
fn outline_controls(ui: &mut egui::Ui, tr: &filmcraft_project::CaptionTrack, menu: &StyleMenu, actions: &mut Vec<(String, Value)>) {
    const DEFAULT_WIDTH: f32 = 2.0;
    let st = &tr.style;
    let track = tr.id.0;
    let enabled = st.outline > 0.0;
    let width = if enabled { st.outline } else { DEFAULT_WIDTH };
    let on = craft::ui::choice::Checkbox::new(Bind::given(enabled)).label(tl!("Outline")).automation_key("text.captions.style.outline").show(ui);
    for event in &on.events {
        if let EditEvent::Commit { after, .. } | EditEvent::Set { after, .. } = event {
            let outline = if *after { width } else { 0.0 };
            actions.push(("captions.setStyle".into(), json!({"track": track, "outline": outline})));
        }
    }
    let field = craft::ui::text::NumberField::new(tl!("Outline Width"), Bind::given(Some(f64::from(width))))
        .range(0.1..=40.0)
        // a fine scrub, as production's outline width dragged 0.2 px per point
        .scrub_step(0.2)
        .fixed_decimals(1)
        .unit("px")
        .enabled(enabled)
        .automation_key("text.captions.style.outlineWidth")
        .select_on_focus()
        .show(ui);
    for event in &field.events {
        if let EditEvent::Commit { after: Some(after), .. } | EditEvent::Set { after: Some(after), .. } = event
            && after.is_finite()
            && *after != f64::from(width)
        {
            actions.push(("captions.setStyle".into(), json!({"track": track, "outline": after})));
        }
    }
    let [r, g, b, a] = st.outline_color;
    let channel = |v: u8| f32::from(v) / 255.0;
    let color = craft::theme::Srgba::new(channel(r), channel(g), channel(b), channel(a));
    // The popover has no enabled prop of its own: the scope greys it out while there is no outline.
    let picked = ui
        .add_enabled_ui(enabled, |ui| {
            craft::color_ui::ui::ColorPopover::new(tl!("Outline Color"), Bind::given(craft::color_ui::ui::PickedColor::rgb(color)))
                .automation_key("text.captions.style.outlineColor")
                .picker(|picker| picker.alpha(true).automation_key("text.captions.style.outlineColor.picker"))
                .show(ui)
        })
        .inner;
    for event in &picked.events {
        if let EditEvent::Commit { after, .. } | EditEvent::Set { after, .. } = event {
            actions.push(("captions.setStyle".into(), json!({"track": track, "outlineColor": after.color.to_rgba().0})));
        }
    }
    eyedropper_toggle(ui, track, "outlineColor", menu, actions);
}
