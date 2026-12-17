use super::*;

impl FilmcraftApp {
    fn workspaces_path(&self) -> Option<std::path::PathBuf> {
        self.session.prefs_path.as_ref().and_then(|p| p.parent()).map(|d| d.join(dock::WORKSPACES_FILE))
    }

    /// Bring the dock's live workspace (`dock_live`) to the layout in `ui.dock`, so the set's edits
    /// take the arrangement in use. A layout already equal is left alone: replacing it would start a
    /// new generation.
    pub(crate) fn sync_live(&mut self) {
        if self.dock_live.layout() != &self.ui.dock {
            let live = std::sync::Arc::make_mut(&mut self.dock_live);
            live.replace(dock::Workspace::new(self.ui.dock.clone()));
        }
    }

    /// Show the current workspace of the set: its name and the layout it shows (its edit, else its
    /// saved layout). Focus and a maximized panel belong to the layout that went.
    pub(crate) fn show_current_workspace(&mut self) {
        if let Some(named) = self.workspaces.current() {
            self.ui.workspace = named.name.clone();
        }
        if let Some(layout) = self.workspaces.layout() {
            self.ui.dock = layout.layout().clone();
        }
        self.dock_focus = None;
        self.dock_focus_pass = None;
        self.dock_raise = None;
        self.dock_raise_pass = None;
        self.ui.keys.maximized = None;
    }

    /// Keep the layout in use as the one to reopen with (`workspaces.json` ▸ `last`), so panel
    /// changes made without Save Changes to this Workspace survive a restart (#2421). Called when
    /// the app closes; a layout that does not validate writes nothing.
    pub fn remember_layout(&mut self) {
        // closed before the first frame brought the workspace back: `ui` still holds the defaults
        if !self.workspace_restored {
            return;
        }
        self.sync_live();
        let live = &*self.dock_live;
        if live.validate().is_err() {
            return;
        }
        // the layout in use is the current workspace's edit: `WorkspacePrefs::from_set` saves it as `last`;
        // a current workspace that names none (an edited or damaged file) has no edit to keep, and the
        // remembered layout stays as saved
        let Some(id) = self.workspaces.current().map(|w| w.id.clone()) else { return };
        self.workspaces.edited.insert(id, live.clone());
        if let Err(e) = self.set_workspaces() {
            log::warn!("{e}");
        }
    }

    /// Return the current workspace `workspace` to its saved layout (Reset to Saved Layout): the
    /// layout remembered for it goes too, so the saved layout is the one to reopen with until the app
    /// closes again. Another workspace is left alone.
    pub fn forget_remembered_layout(&mut self, workspace: &str) -> Result<(), String> {
        if self.workspaces.current().is_none_or(|w| w.name != workspace) {
            return Ok(());
        }
        self.sync_live();
        let live = std::sync::Arc::make_mut(&mut self.dock_live);
        self.workspaces.reset(live).map_err(|_| format!("unknown workspace `{workspace}`"))?;
        self.show_current_workspace();
        self.set_workspaces()
    }

    /// At launch, after the workspace in use came back: its remembered layout, when the one
    /// remembered belongs to it (a layout of another workspace leaves the saved layout in place).
    pub(crate) fn restore_remembered_layout(&mut self, workspace: &str) {
        if self.workspaces.current().is_some_and(|w| w.name == workspace)
            && let Some(layout) = self.workspaces.layout()
        {
            self.ui.dock = layout.layout().clone();
        }
    }

    /// Write the workspaces to the data directory.
    pub fn set_workspaces(&mut self) -> Result<(), String> {
        let mut prefs = dock::WorkspacePrefs::from_set(&self.workspaces);
        if prefs.last.is_none() && self.workspaces.current().is_none() {
            prefs.last = self.unrestored_layout.clone();
        }
        match self.workspaces_path() {
            Some(p) => {
                // the set holds only the entries this version reads; the others stay in the file
                prefs.keep_unreadable(&dock::WorkspacePrefs::load(&p));
                prefs.save(&p).map_err(|e| format!("saving workspaces: {e}"))
            }
            None => Ok(()),
        }
    }

    pub fn set_workspace(&mut self, name: &str) {
        let Some(id) = dock::workspace_id(&self.workspaces, name) else {
            self.ui.status = format!("unknown workspace `{name}`");
            return;
        };
        let switched = self.workspaces.current != id;
        if switched {
            // another workspace leaves Help's practice, as leaving the panel does
            self.ui.script.leave_practice();
        }
        self.sync_live();
        let live = std::sync::Arc::make_mut(&mut self.dock_live);
        if self.workspaces.select(&id, live).is_err() {
            self.ui.status = format!("unknown workspace `{name}`");
            return;
        }
        self.show_current_workspace();
        if switched && let Err(e) = self.set_workspaces() {
            self.ui.status = e;
        }
    }

    pub fn show_panel(&mut self, p: PanelKind) {
        // closed while floating: it floats again where it was (#1985); taken before the Timeline's
        // own restore below docks it
        let open = self.ui.dock.contains(&p);
        let refloat = match self.ui.closed_floating.iter().position(|(k, _)| *k == p) {
            Some(i) if !open => Some(self.ui.closed_floating.remove(i).1),
            _ => None,
        };
        // a bin panel opens as a window of its own
        let refloat = refloat.or_else(|| (matches!(p, PanelKind::Bin(_)) && !open).then_some(dock::BIN_WINDOW));
        if p == PanelKind::Timeline {
            self.ui.dock.restore_timeline();
        }
        if !self.ui.dock.contains(&p) {
            let near = match p {
                // a side panel beside Properties (or Essential Sound), never over the Program monitor
                PanelKind::TextToSpeech => [PanelKind::Properties, PanelKind::EssentialSound, PanelKind::EssentialGraphics]
                    .into_iter()
                    .find(|k| self.ui.dock.contains(k))
                    .unwrap_or(PanelKind::Program),
                PanelKind::LumetriColor | PanelKind::EssentialGraphics | PanelKind::EssentialSound | PanelKind::Properties => PanelKind::Program,
                PanelKind::Source
                | PanelKind::EffectControls
                | PanelKind::AudioClipMixer
                | PanelKind::Metadata
                | PanelKind::LumetriScopes
                | PanelKind::AudioTrackMixer
                | PanelKind::Text
                | PanelKind::Script
                | PanelKind::ReferenceMonitor
                | PanelKind::Timecode => PanelKind::Source,
                _ => PanelKind::Project,
            };
            self.ui.dock.open_near(p, near);
        }
        if let Some(rect) = refloat.filter(|r| r.iter().all(|v| v.is_finite())) {
            let rect = [rect[0], rect[1], rect[2].max(160.0), rect[3].max(120.0)];
            if let Err(e) = self.apply_dock(craft::behavior::dock::Action::float(p, dock::rect_of(rect))) {
                // refused (it is the only docked panel left): it stays docked, and its floating
                // place is kept rather than lost
                log::warn!("could not float {} again: {e}", p.id());
                self.ui.closed_floating.push((p, rect));
            }
        }
        let _ = self.apply_dock(craft::behavior::dock::Action::activate(p));
        self.ui.focused = p;
    }

    /// Reveal in Project: bring the Project panel forward, showing the bin that holds `item` with
    /// the search cleared, so the item is selected and on show.
    pub(crate) fn reveal_in_project(&mut self, item: filmcraft_project::ItemId) {
        self.reveal_items_in_project(&[item]);
    }

    /// Selects and reveals one or more items in the Project panel.
    /// - Single item: jumps into its holding bin (or expands parent bins in List view) and highlights it.
    /// - Multiple items: keeps the full batch highlighted; if they span multiple bins, switches to List
    ///   view at the project root and expands every ancestor bin so all matching items are highlighted at once.
    pub(crate) fn reveal_items_in_project(&mut self, items: &[filmcraft_project::ItemId]) {
        if items.is_empty() {
            return;
        }
        fn path(b: &filmcraft_project::Bin, item: filmcraft_project::ItemId, depth: usize, out: &mut Vec<u64>) -> bool {
            if depth > 256 {
                return false;
            }
            for c in &b.children {
                match c {
                    filmcraft_project::BinEntry::Item(i) if *i == item => return true,
                    filmcraft_project::BinEntry::Bin(inner) => {
                        out.push(inner.id.0);
                        if path(inner, item, depth + 1, out) {
                            return true;
                        }
                        out.pop();
                    }
                    _ => {}
                }
            }
            false
        }
        let mut all_bins: Vec<Vec<u64>> = Vec::with_capacity(items.len());
        let mut first_found = false;
        for (idx, &item) in items.iter().enumerate() {
            let mut bins = Vec::new();
            let found = path(&self.session.project.root, item, 0, &mut bins);
            if idx == 0 {
                first_found = found;
            }
            if found {
                all_bins.push(bins);
            }
        }
        self.session.state.project_selection = items.to_vec();
        let same_parent = all_bins.first().is_some_and(|first| {
            let parent = first.last().copied();
            all_bins.iter().all(|b| b.last().copied() == parent)
        });
        // Multiple items spread across different bins cannot be shown together in Icon/Freeform view:
        // switch to List view and expand every ancestor bin so all duplicates highlight together.
        if items.len() > 1 && !same_parent && self.session.prefs.project_panel.view.mode != filmcraft_engine::project_panel::ViewMode::List {
            self.session.prefs.project_panel.view.mode = filmcraft_engine::project_panel::ViewMode::List;
        }
        let list = self.session.prefs.project_panel.view.mode == filmcraft_engine::project_panel::ViewMode::List;
        use crate::panels::project::ProjectKey;
        self.ui.project_panel.active_tab = None;
        self.ui.project_panel.selected_bin = None;
        let main = &mut self.ui.project_panel.main;
        if list {
            main.shown = None;
            for bins in &all_bins {
                for &bin in bins {
                    main.expanded.set(&ProjectKey::Bin(bin), true);
                }
            }
        } else {
            main.shown = if first_found { all_bins.first().and_then(|b| b.last().copied()).map(ProjectKey::Bin) } else { None };
        }
        main.search.clear();
        self.ui.project_panel.reveal = first_found.then_some(items[0].0);
        self.show_panel(PanelKind::Project);
    }

    /// When a deduplicated import skipped files already in the project, reveals and highlights all of them.
    pub(crate) fn reveal_existing_imports(&mut self, value: &serde_json::Value) {
        let Some(existing) = value.get("existing").and_then(serde_json::Value::as_array) else { return };
        let items: Vec<filmcraft_project::ItemId> = existing.iter().filter_map(serde_json::Value::as_u64).map(filmcraft_project::ItemId).collect();
        if items.is_empty() {
            return;
        }
        self.reveal_items_in_project(&items);
        self.ui.status = tlf!("Already in the project: {n}", n = items.len());
    }
}
