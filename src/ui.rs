//! The Dashboard window: Projects (create, add, open with an engine) and Engines (built-in
//! Cocos Creator versions, custom engine folders, create a custom engine from a version).

use std::path::PathBuf;
use std::sync::mpsc::Receiver;
use std::sync::{Arc, Mutex};

use egui::{RichText, Ui};

use super::infra::{
    CreatorEngineCatalog, DataScaffolder, GitHubEditorInstaller, JsonDashboardStore,
    ProcessEditorLauncher,
};
use super::model::EngineSource;
use super::service::DashboardService;
use cocos_shared::engines::EngineEvent;
use cocos_shared::style::ThemeProfile;
use cocos_shared::theme;

#[derive(PartialEq, Clone, Copy)]
pub(crate) enum Tab {
    Projects,
    Engines,
}

struct NewProject {
    name: String,
    location: String,
    template: String,
    engine: String,
}

pub struct DashboardApp {
    svc: DashboardService,
    updates: super::update_service::DashboardUpdates,
    tab: Tab,
    search: String,
    project_filter:usize,
    project_health:Option<(PathBuf,cocos_shared::project_health::Health)>,
    new_project: Option<NewProject>,
    add_path: String,
    engine_path: String,
    copy_from: String,
    copy_to: String,
    editor_folder: String,
    release_tags: Vec<String>,
    release_pick: String,
    releases_note: String,
    releases_loaded: bool,
    editor_build: Option<Receiver<Result<(), String>>>,
    engine_git: Option<Receiver<Result<(), String>>>,
    job: Option<(PathBuf, Receiver<EngineEvent>)>,
    job_log: Vec<String>,
    error: Option<String>,
    screenshot: Option<(
        PathBuf,
        u32,
        bool,
        Arc<Mutex<Option<Arc<egui::ColorImage>>>>,
    )>,
}

impl DashboardApp {
    pub(crate) fn new(ctx: &egui::Context, screenshot: Option<PathBuf>, initial_tab: Tab) -> Self {
        theme::install(ctx, &ThemeProfile::default());
        let store = JsonDashboardStore::default_location();
        let first_run = !store.file.exists();
        let mut svc = DashboardService::new(
            Box::new(store),
            Box::new(CreatorEngineCatalog),
            Box::new(DataScaffolder),
            Box::new(ProcessEditorLauncher),
            Box::new(GitHubEditorInstaller),
        );
        // First run: list the editor repository's sample project, when the editor is found.
        if first_run
            && screenshot.is_none()
            && let Some(sample) = svc
                .editor_program()
                .as_deref()
                .and_then(super::infra::sample_project_near)
        {
            let _ = svc.add_existing(&sample);
        }
        let copy_to = std::env::current_exe()
            .ok()
            .and_then(|p| p.ancestors().nth(4).map(|a| a.join("engine")))
            .map(|p| p.display().to_string())
            .unwrap_or_default();
        let mut updates = super::update_service::DashboardUpdates::default();
        if screenshot.is_none() { updates.check(&super::update_infra::GitHubDashboardUpdates); }
        Self {
            svc,
            updates,
            tab: initial_tab,
            search: String::new(),
            project_filter:0,
            project_health:None,
            new_project: None,
            add_path: String::new(),
            engine_path: String::new(),
            copy_from: String::new(),
            copy_to,
            editor_folder: String::new(),
            release_tags: Vec::new(),
            release_pick: String::new(),
            releases_note: String::new(),
            releases_loaded: false,
            editor_build: None,
            engine_git: None,
            job: None,
            job_log: Vec::new(),
            error: None,
            screenshot: screenshot.map(|p| (p, 0, false, Arc::new(Mutex::new(None)))),
        }
    }

    fn dashboard_update_window(&mut self, ctx: &egui::Context) {
        use super::update_service::UpdateState;
        let UpdateState::Available(release) = &self.updates.state else { return };
        let tag = release.tag_name.clone();
        let notes: String = release.body.as_deref().unwrap_or("No release notes provided.").chars().take(8000).collect();
        let mut open = true;
        let mut accept = false;
        let mut later = false;
        egui::Window::new("Dashboard update available")
            .id(egui::Id::new("dashboard-update"))
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .open(&mut open).collapsible(false).default_width(440.0)
            .show(ctx, |ui| {
                ui.label(RichText::new(format!("v{} → {}", super::update_model::CURRENT_VERSION, tag)).strong());
                ui.label("A new stable Dashboard release is available. Update now?");
                egui::ScrollArea::vertical().max_height(230.0).show(ui, |ui| {
                    ui.label(notes);
                });
                ui.label("Update opens the official release page to download and replace Dashboard manually. Your projects and settings are kept.");
                ui.horizontal(|ui| {
                    accept = ui.button(RichText::new("Update — open release").strong()).clicked();
                    later = ui.button("Later").clicked();
                });
            });
        if accept {
            if let Some(url) = self.updates.accept() { ctx.open_url(egui::OpenUrl::new_tab(url)); }
        } else if later || !open { self.updates.dismiss(); }
    }

    fn report<T>(&mut self, r: Result<T, String>) -> Option<T> {
        match r {
            Ok(v) => {
                self.error = None;
                Some(v)
            }
            Err(e) => {
                self.error = Some(e);
                None
            }
        }
    }

    fn projects(&mut self, ui: &mut Ui) {
        let pal = theme::palette(ui);
        ui.horizontal(|ui| {
            if ui.button(RichText::new("+ New Project").strong()).clicked() {
                let engine = self.svc.default_engine().map(|e| e.id).unwrap_or_default();
                let template = self
                    .svc
                    .templates()
                    .first()
                    .map(|t| t.id.clone())
                    .unwrap_or_default();
                self.new_project = Some(NewProject {
                    name: "NewProject".into(),
                    location: self.svc.projects_folder().display().to_string(),
                    template,
                    engine,
                });
            }
            ui.separator();
            ui.add(
                egui::TextEdit::singleline(&mut self.add_path)
                    .hint_text("Folder of an existing project")
                    .desired_width(320.0),
            );
            if ui.button("Add").clicked() {
                let p = PathBuf::from(self.add_path.trim().trim_matches('"'));
                let r = self.svc.add_existing(&p);
                if self.report(r).is_some() {
                    self.add_path.clear();
                }
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.add(
                    egui::TextEdit::singleline(&mut self.search)
                        .hint_text("Search projects")
                        .desired_width(200.0),
                );
            });
        });
        ui.separator();
        ui.horizontal(|ui|{for (i,label) in ["All","Recent","Favorites"].iter().enumerate(){ui.selectable_value(&mut self.project_filter,i,*label);}});
        if let Some((path,health))=&self.project_health{
            ui.group(|ui|{
                ui.strong(format!("Health · {}",path.display()));
                ui.label(format!("Engine version {} · managed V2 {}",health.engine_version.as_deref().unwrap_or("unknown"),if health.managed_stage{"producer present"}else{"not present"}));
                if health.findings.is_empty(){ui.label("Structural checks clear (not runtime qualification)");}
                for f in &health.findings{ui.label(format!("{} · {}: {}",f.level,f.area,f.message));}
            });
            if ui.button("Close Health").clicked(){self.project_health=None;}
        }
        let engines = self.svc.engines();
        let projects = self.svc.project_rows(self.project_filter,&self.search);
        if projects.is_empty() {
            ui.add_space(30.0);
            ui.vertical_centered(|ui| {
                ui.label(RichText::new("No matching projects").size(16.0));
                ui.label(
                    RichText::new(
                        "Create one with New Project, or add an existing project folder.",
                    )
                    .color(pal.text_weak),
                );
            });
            return;
        }
        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            for p in projects.into_iter() {
                let exists = p.path.is_dir();
                let assigned=engines.iter().any(|e|e.id==p.engine&&e.path.is_dir());
                // The whole card senses clicks before its buttons do, so they still win; a
                // double-click anywhere else on it opens the project.
                let card = ui.scope_builder(egui::UiBuilder::new().id_salt(("card", &p.path)).sense(egui::Sense::click()), |ui| {
                let hovered = ui.response().hovered();
                egui::Frame::new().fill(if hovered { pal.fill_emphasis } else { pal.fill_important }).corner_radius(4.0).inner_margin(8.0).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        ui.vertical(|ui| {
                            ui.label(RichText::new(&p.name).size(15.0).strong());
                            let path = p.path.display().to_string();
                            ui.label(RichText::new(if exists { path } else { format!("{path} (missing)") }).small().color(if exists { pal.text_weak } else { pal.error }));
                            let when = if p.last_opened == 0 { "never opened".to_owned() } else { ago(p.last_opened) };
                            ui.label(RichText::new(when).small().color(pal.text_weak));
                        });
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.add_enabled(exists&&assigned, egui::Button::new(RichText::new("Open").strong()).min_size(egui::vec2(70.0, 26.0))).clicked() {
                                self.open_project(&p.path);
                            }
                            if ui.small_button(if p.favorite{"Unpin"}else{"Pin"}).clicked(){let r=self.svc.toggle_favorite(&p.path);self.report(r);}
                            if ui.small_button("Health").clicked(){let r=self.svc.project_health(&p.path);if let Some(h)=self.report(r){self.project_health=Some((p.path.clone(),h));}}
                            if theme::trash_button(ui, 26.0, "Remove from the list (the project's files are kept)").clicked() {
                                self.svc.remove_project(&p.path);
                            }
                            let menu_rect = ui.allocate_exact_size(egui::vec2(22.0, 26.0), egui::Sense::hover()).0;
                            theme::kebab_menu(ui, Some(menu_rect), ("project-menu", &p.path), |ui| {
                                if ui.button("Open").clicked() {
                                    self.open_project(&p.path);
                                    ui.close();
                                }
                                if ui.button("Show in folder").clicked() {
                                    self.svc.reveal(&p.path);
                                    ui.close();
                                }
                                if ui.button("Remove from list").on_hover_text("The project's files are kept").clicked() {
                                    self.svc.remove_project(&p.path);
                                    ui.close();
                                }
                            });
                            let current = engines.iter().find(|e| e.id == p.engine).map(|e| e.label()).unwrap_or_else(|| "Choose engine".into());
                            let mut chosen = p.engine.clone();
                            egui::ComboBox::from_id_salt(("engine", &p.path)).selected_text(current).width(260.0).show_ui(ui, |ui| {
                                for e in &engines {
                                    ui.selectable_value(&mut chosen, e.id.clone(), e.label()).on_hover_text(e.path.display().to_string());
                                }
                            });
                            if chosen != p.engine {
                                self.svc.set_project_engine(&p.path, &chosen);
                            }
                            ui.label(RichText::new("Engine").color(pal.text_weak));
                        });
                    });
                });
                });
                if card.response.double_clicked() && exists&&assigned {
                    self.open_project(&p.path);
                }
                card.response.on_hover_text(if exists { "Double-click to open" } else { "The folder is missing" });
                ui.add_space(4.0);
            }
        });
    }

    fn new_project_window(&mut self, ctx: &egui::Context) {
        let Some(np) = &mut self.new_project else {
            return;
        };
        let mut open = true;
        let mut create = false;
        let templates = self.svc.templates();
        let engines = self.svc.engines();
        egui::Window::new("New Project")
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .default_width(460.0)
            .show(ctx, |ui| {
                egui::Grid::new("np")
                    .num_columns(2)
                    .spacing([12.0, 8.0])
                    .show(ui, |ui| {
                        ui.label("Name");
                        ui.text_edit_singleline(&mut np.name);
                        ui.end_row();
                        ui.label("Location");
                        ui.add(egui::TextEdit::singleline(&mut np.location).desired_width(320.0));
                        ui.end_row();
                        ui.label("Engine");
                        let label = engines
                            .iter()
                            .find(|e| e.id == np.engine)
                            .map(|e| e.label())
                            .unwrap_or_else(|| "none found".into());
                        egui::ComboBox::from_id_salt("np-engine")
                            .selected_text(label)
                            .width(320.0)
                            .show_ui(ui, |ui| {
                                for e in &engines {
                                    ui.selectable_value(&mut np.engine, e.id.clone(), e.label());
                                }
                            });
                        ui.end_row();
                    });
                ui.add_space(6.0);
                ui.label(RichText::new("Template").strong());
                for t in &templates {
                    ui.radio_value(
                        &mut np.template,
                        t.id.clone(),
                        RichText::new(&t.name).strong(),
                    );
                    ui.label(RichText::new(&t.description).small().weak());
                }
                ui.add_space(8.0);
                ui.label(
                    RichText::new(format!(
                        "Creates {}",
                        PathBuf::from(&np.location).join(&np.name).display()
                    ))
                    .small()
                    .weak(),
                );
                if ui.button(RichText::new("Create & Open").strong()).clicked() {
                    create = true;
                }
            });
        if create {
            let np = self.new_project.take().expect("open");
            let r = self.svc.create_project(
                &np.name,
                &PathBuf::from(np.location.trim()),
                &np.template,
                &np.engine,
            );
            if let Some(folder) = self.report(r) {
                self.open_project(&folder);
            } else {
                self.new_project = Some(np);
            }
        } else if !open {
            self.new_project = None;
        }
    }

    fn open_project(&mut self, folder: &std::path::Path) {
        if self.svc.editor_program().is_none() {
            self.tab = Tab::Engines;
            self.error =
                Some("No editor yet. Choose a release, git main, or a custom folder.".into());
            return;
        }
        let r = self.svc.open_project(folder);
        self.report(r);
    }

    fn load_releases(&mut self) {
        self.releases_loaded = true;
        // Screenshot mode is a local render probe, not a live GitHub check.
        if self.screenshot.is_some() {
            self.release_tags.clear();
            self.release_pick.clear();
            self.releases_note = "Release lookup disabled in screenshot mode.".into();
            return;
        }
        match self.svc.list_releases() {
            Ok(list) => {
                self.release_pick = list.first().map(|r| r.tag.clone()).unwrap_or_default();
                self.releases_note = if list.is_empty() {
                    "No tagged release for this OS yet. Use git main or a custom folder.".into()
                } else {
                    String::new()
                };
                self.release_tags = list.into_iter().map(|r| r.tag).collect();
            }
            Err(e) => {
                self.release_tags.clear();
                self.releases_note = e;
            }
        }
    }

    /// Which editor program "Open" starts.
    fn editor_program(&mut self, ui: &mut Ui) {
        if !self.releases_loaded {
            self.load_releases();
        }
        let pal = theme::palette(ui);
        ui.label(RichText::new("Editor").strong());
        ui.label(
            RichText::new(
                "Only the Dashboard is installed first. Pick where the editor comes from.",
            )
            .small()
            .color(pal.text_weak),
        );
        match self.svc.active_managed().cloned() {
            Some(ed) if ed.path.is_file() => {
                ui.label(
                    RichText::new(format!(
                        "Using {} — {}",
                        ed.source_label(),
                        ed.path.display()
                    ))
                    .small()
                    .color(pal.text_weak),
                );
            }
            Some(ed) => {
                ui.label(
                    RichText::new(format!(
                        "{} is missing ({})",
                        ed.source_label(),
                        ed.path.display()
                    ))
                    .small()
                    .color(pal.error),
                );
            }
            None => match self.svc.editor_program() {
                Some(p) => {
                    ui.label(
                        RichText::new(format!("Found {}", p.display()))
                            .small()
                            .color(pal.text_weak),
                    );
                }
                None => {
                    ui.label(RichText::new("No editor yet").small().color(pal.error));
                }
            },
        }
        if self.svc.managed_editors().len() > 1 {
            let mut pick = self
                .svc
                .active_managed()
                .map(|e| e.id.clone())
                .unwrap_or_default();
            let editors: Vec<_> = self.svc.managed_editors().to_vec();
            ui.horizontal(|ui| {
                ui.label("Active");
                egui::ComboBox::from_id_salt("active-editor")
                    .selected_text(
                        editors
                            .iter()
                            .find(|e| e.id == pick)
                            .map(|e| e.source_label())
                            .unwrap_or_default(),
                    )
                    .show_ui(ui, |ui| {
                        for e in &editors {
                            ui.selectable_value(&mut pick, e.id.clone(), e.source_label());
                        }
                    });
            });
            if self.svc.active_managed().map(|e| e.id.as_str()) != Some(pick.as_str()) {
                let chosen = self.svc.select_editor(&pick);
                self.report(chosen);
            }
        }
        ui.add_space(6.0);
        ui.label(RichText::new("Version").strong());
        ui.horizontal(|ui| {
            egui::ComboBox::from_id_salt("editor-release")
                .selected_text(if self.release_pick.is_empty() {
                    "none".into()
                } else {
                    self.release_pick.clone()
                })
                .show_ui(ui, |ui| {
                    for tag in &self.release_tags {
                        ui.selectable_value(&mut self.release_pick, tag.clone(), tag);
                    }
                });
            if ui.button("Download").clicked() {
                let tag = self.release_pick.clone();
                let installed = self.svc.install_release(&tag);
                self.report(installed);
            }
            if ui.button("Refresh").clicked() {
                self.load_releases();
            }
        });
        if !self.releases_note.is_empty() {
            ui.label(
                RichText::new(&self.releases_note)
                    .small()
                    .color(pal.text_weak),
            );
        }
        ui.add_space(6.0);
        ui.label(RichText::new("Git main").strong());
        ui.horizontal(|ui| {
            let busy = self.editor_build.is_some();
            if ui.add_enabled(!busy, egui::Button::new("Get latest")).clicked() {
                let latest = self.svc.install_git_latest();
                self.report(latest);
            }
            if ui.add_enabled(!busy, egui::Button::new("Build")).on_hover_text("cargo build --release in the git checkout. Does nothing until Get latest has cloned the repo.").clicked() {
                match self.svc.start_git_build() {
                    Ok(rx) => self.editor_build = Some(rx),
                    Err(e) => self.error = Some(e),
                }
            }
            if busy {
                ui.add(egui::Spinner::new());
            }
        });
        ui.add_space(6.0);
        ui.label(RichText::new("Custom folder").strong());
        ui.horizontal(|ui| {
            ui.add(
                egui::TextEdit::singleline(&mut self.editor_folder)
                    .hint_text("Folder or path of cocos_editor_rs")
                    .desired_width(420.0),
            );
            if ui.button("Use folder").clicked() {
                let p = PathBuf::from(self.editor_folder.trim().trim_matches('"'));
                let used = self.svc.use_custom_folder(&p);
                if self.report(used).is_some() {
                    self.editor_folder.clear();
                }
            }
        });
        ui.separator();
    }

    fn engines(&mut self, ui: &mut Ui) {
        self.editor_program(ui);
        let pal = theme::palette(ui);
        ui.label(RichText::new("Engines decide the API a project is built and type-checked against. The editor can compile a custom engine and update the IDE API, but engines are managed here.").color(pal.text_weak));
        ui.separator();
        let engines = self.svc.engines();
        let default = self.svc.default_engine().map(|e| e.id);
        egui::Grid::new("engines")
            .num_columns(4)
            .striped(true)
            .spacing([14.0, 6.0])
            .show(ui, |ui| {
                for h in ["Engine", "Folder", "Default", ""] {
                    ui.label(RichText::new(h).strong());
                }
                ui.end_row();
                for e in &engines {
                    ui.label(e.label());
                    ui.label(RichText::new(e.path.display().to_string()).small());
                    if ui
                        .radio(default.as_deref() == Some(e.id.as_str()), "")
                        .on_hover_text("Engine for new projects")
                        .clicked()
                    {
                        self.svc.set_default_engine(&e.id);
                    }
                    ui.horizontal(|ui| {
                        if ui.small_button("Show").clicked() {
                            self.svc.reveal(&e.path);
                        }
                        if e.source == EngineSource::Custom
                            && theme::trash_button(
                                ui,
                                20.0,
                                "Remove this engine from the list (its files are kept)",
                            )
                            .clicked()
                        {
                            self.svc.remove_custom_engine(&e.id);
                        }
                    });
                    ui.end_row();
                }
            });
        if engines.is_empty() {
            ui.colored_label(
                pal.warn,
                "No Cocos Creator found. Install one, or add a custom engine folder below.",
            );
        }
        ui.add_space(10.0);
        ui.label(RichText::new("Custom engine from Git").strong());
        ui.horizontal(|ui| {
            let busy = self.engine_git.is_some();
            if ui.add_enabled(!busy && self.job.is_none(), egui::Button::new("Get / update engine (git main)"))
                .on_hover_text("Clone or fast-forward PhuNope/cc-engine-custom; does not compile the engine")
                .clicked()
            {
                let result = self.svc.install_engine_from_git();
                if let Some(rx) = self.report(result) {
                    self.engine_git = Some(rx);
                }
            }
            if busy {
                ui.add(egui::Spinner::new());
                ui.label("Downloading / updating engine...");
            }
        });
        ui.add_space(10.0);
        ui.label(RichText::new("Add a custom engine folder").strong());
        ui.horizontal(|ui| {
            ui.add(
                egui::TextEdit::singleline(&mut self.engine_path)
                    .hint_text("Folder with the engine's package.json")
                    .desired_width(380.0),
            );
            if ui.button("Add").clicked() {
                let r = self
                    .svc
                    .add_custom_engine(&PathBuf::from(self.engine_path.trim().trim_matches('"')));
                if self.report(r).is_some() {
                    self.engine_path.clear();
                }
            }
        });
        ui.add_space(10.0);
        ui.label(RichText::new("Create a custom engine (its own git repository)").strong());
        ui.horizontal(|ui| {
            let builtins: Vec<_> = engines
                .iter()
                .filter(|e| e.source == EngineSource::Builtin)
                .cloned()
                .collect();
            if self.copy_from.is_empty()
                && let Some(b) = builtins.first()
            {
                self.copy_from = b.id.clone();
            }
            ui.label("Copy");
            let label = builtins
                .iter()
                .find(|e| e.id == self.copy_from)
                .map(|e| e.label())
                .unwrap_or_default();
            egui::ComboBox::from_id_salt("copy-from")
                .selected_text(label)
                .show_ui(ui, |ui| {
                    for b in &builtins {
                        ui.selectable_value(&mut self.copy_from, b.id.clone(), b.label());
                    }
                });
            ui.label("to");
            ui.add(egui::TextEdit::singleline(&mut self.copy_to).desired_width(300.0));
            let busy = self.job.is_some();
            if ui.add_enabled(!busy && self.engine_git.is_none(), egui::Button::new("Create")).clicked() {
                let target = PathBuf::from(self.copy_to.trim().trim_matches('"'));
                let r = self
                    .svc
                    .create_custom_engine(&self.copy_from.clone(), &target);
                if let Some(rx) = self.report(r) {
                    self.job_log.clear();
                    self.job = Some((target, rx));
                }
            }
            if busy {
                ui.add(egui::Spinner::new());
            }
        });
        if !self.job_log.is_empty() {
            egui::ScrollArea::vertical()
                .max_height(140.0)
                .stick_to_bottom(true)
                .show(ui, |ui| {
                    for l in &self.job_log {
                        ui.label(RichText::new(l).monospace().small());
                    }
                });
        }
    }

    fn poll_engine_git(&mut self, ctx: &egui::Context) {
        let Some(rx) = self.engine_git.as_ref() else { return };
        match rx.try_recv() {
            Ok(result) => {
                self.engine_git = None;
                let installed = self.svc.finish_engine_from_git(result);
                self.report(installed);
            }
            Err(std::sync::mpsc::TryRecvError::Empty) => {
                ctx.request_repaint_after(std::time::Duration::from_millis(200));
            }
            Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                self.engine_git = None;
                self.error = Some("Engine download stopped".into());
            }
        }
    }

    fn poll_editor_build(&mut self, ctx: &egui::Context) {
        let status = {
            let Some(rx) = self.editor_build.as_ref() else {
                return;
            };
            rx.try_recv()
        };
        match status {
            Ok(result) => {
                self.editor_build = None;
                let built = self.svc.finish_git_build(result);
                self.report(built);
            }
            Err(std::sync::mpsc::TryRecvError::Empty) => {
                ctx.request_repaint_after(std::time::Duration::from_millis(200))
            }
            Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                self.editor_build = None;
                self.error = Some("Editor build stopped".into());
            }
        }
    }

    fn poll_job(&mut self, ctx: &egui::Context) {
        let Some((target, rx)) = &self.job else {
            return;
        };
        let target = target.clone();
        let mut done = None;
        while let Ok(ev) = rx.try_recv() {
            match ev {
                EngineEvent::Line(l) => self.job_log.push(l),
                EngineEvent::Done(r) => done = Some(r),
            }
        }
        match done {
            Some(Ok(())) => {
                self.job = None;
                self.svc.finish_custom_engine(&target);
            }
            Some(Err(e)) => {
                self.job = None;
                self.error = Some(e);
            }
            None => ctx.request_repaint_after(std::time::Duration::from_millis(100)),
        }
    }

    fn drive_screenshot(&mut self, ctx: &egui::Context) {
        let Some((path, frames, requested, slot)) = &mut self.screenshot else {
            return;
        };
        ctx.send_viewport_cmd(egui::ViewportCommand::RequestPaintWhileHidden);
        ctx.request_repaint();
        *frames += 1;
        if *frames >= 120 && !*requested {
            *requested = true;
            let s = slot.clone();
            ctx.request_screenshot(move |img| {
                if let Ok(mut g) = s.lock() {
                    *g = Some(img);
                }
            });
        }
        if let Some(img) = slot.lock().ok().and_then(|mut g| g.take()) {
            let [w, h] = img.size;
            let bytes: Vec<u8> = img.pixels.iter().flat_map(|p| p.to_array()).collect();
            if let Some(d) = path.parent() {
                let _ = std::fs::create_dir_all(d);
            }
            let _ = image::save_buffer(
                &*path,
                &bytes,
                w as u32,
                h as u32,
                image::ExtendedColorType::Rgba8,
            );
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
        if *frames > 1200 {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
    }
}

fn ago(t: u64) -> String {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(t);
    let s = now.saturating_sub(t);
    match s {
        0..=59 => "opened just now".into(),
        60..=3599 => format!("opened {} min ago", s / 60),
        3600..=86_399 => format!("opened {} h ago", s / 3600),
        _ => format!("opened {} days ago", s / 86_400),
    }
}

impl eframe::App for DashboardApp {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.drive_screenshot(&ctx);
        self.poll_editor_build(&ctx);
        self.poll_engine_git(&ctx);
        self.poll_job(&ctx);
        if self.updates.poll() { ctx.request_repaint_after(std::time::Duration::from_millis(100)); }
        let pal = theme::palette(ui);
        egui::Panel::left("nav")
            .exact_size(170.0)
            .frame(
                egui::Frame::new()
                    .fill(pal.fill_emphasis)
                    .inner_margin(10.0),
            )
            .show(ui, |ui| {
                ui.label(RichText::new("Project Dashboard").size(16.0).strong());
                ui.add_space(12.0);
                for (t, label) in [(Tab::Projects, "Projects"), (Tab::Engines, "Engines")] {
                    if ui
                        .add_sized(
                            [150.0, 28.0],
                            egui::Button::selectable(self.tab == t, label),
                        )
                        .clicked()
                    {
                        self.tab = t;
                    }
                }
                ui.with_layout(egui::Layout::bottom_up(egui::Align::Min), |ui| {
                    if self.screenshot.is_none() {
                        use super::update_service::UpdateState;
                        match &self.updates.state {
                            UpdateState::Checking => { ui.add(egui::Spinner::new()); ui.label("Checking updates…"); }
                            UpdateState::Failed(e) => { ui.label(RichText::new("Update check unavailable").small()).on_hover_text(e); }
                            _ => {}
                        }
                        if ui.add_enabled(!matches!(self.updates.state, UpdateState::Checking), egui::Button::new("Check for updates")).clicked() {
                            self.updates.check(&super::update_infra::GitHubDashboardUpdates);
                        }
                    }
                    ui.label(
                        RichText::new(format!("v{}", env!("CARGO_PKG_VERSION")))
                            .small()
                            .color(pal.text_weak),
                    );
                    ui.label(
                        RichText::new("No sign-in needed")
                            .small()
                            .color(pal.text_weak),
                    );
                });
            });
        egui::Panel::bottom("status")
            .frame(
                egui::Frame::new()
                    .fill(pal.fill_emphasis)
                    .inner_margin(egui::Margin::symmetric(8, 3)),
            )
            .show(ui, |ui| {
                match &self.error {
                    Some(e) => ui.colored_label(pal.error, e),
                    None => ui.label(
                        RichText::new(
                            self.svc
                                .log
                                .last()
                                .cloned()
                                .unwrap_or_else(|| "Ready".into()),
                        )
                        .small()
                        .color(pal.text_weak),
                    ),
                };
            });
        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(pal.fill).inner_margin(12.0))
            .show(ui, |ui| match self.tab {
                Tab::Projects => self.projects(ui),
                Tab::Engines => self.engines(ui),
            });
        self.new_project_window(&ctx);
        self.dashboard_update_window(&ctx);
    }
}
