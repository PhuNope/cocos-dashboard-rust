//! Dashboard use cases: projects (create, add, remove, choose engine, open) and engines
//! (discover built-in, add or create custom). The editor is only started from here.

use std::path::{Path, PathBuf};
use std::sync::mpsc::Receiver;

use super::model::{DashboardState, EngineEntry, ProjectEntry, ProjectTemplate};
use super::ports::{DashboardStore, EditorLauncher, EngineCatalog, ProjectScaffolder};
use cocos_shared::engines::EngineEvent;

pub struct DashboardService {
    pub state: DashboardState,
    builtin: Vec<EngineEntry>,
    store: Box<dyn DashboardStore>,
    catalog: Box<dyn EngineCatalog>,
    scaffolder: Box<dyn ProjectScaffolder>,
    launcher: Box<dyn EditorLauncher>,
    /// Messages for the status line, newest last.
    pub log: Vec<String>,
}

fn now() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

impl DashboardService {
    pub fn new(store: Box<dyn DashboardStore>, catalog: Box<dyn EngineCatalog>, scaffolder: Box<dyn ProjectScaffolder>, launcher: Box<dyn EditorLauncher>) -> Self {
        let state = store.load();
        let builtin = catalog.discover_builtin();
        Self { state, builtin, store, catalog, scaffolder, launcher, log: Vec::new() }
    }

    fn save(&mut self) {
        if let Err(e) = self.store.save(&self.state) {
            self.log.push(format!("Can't save the dashboard list: {e}"));
        }
    }

    // ---- engines ------------------------------------------------------------------------------

    /// Built-in engines first (newest first), then custom ones.
    pub fn engines(&self) -> Vec<EngineEntry> {
        self.builtin.iter().chain(self.state.custom_engines.iter()).cloned().collect()
    }

    pub fn engine(&self, id: &str) -> Option<EngineEntry> {
        self.engines().into_iter().find(|e| e.id == id)
    }

    pub fn default_engine(&self) -> Option<EngineEntry> {
        self.state.default_engine.as_deref().and_then(|id| self.engine(id)).or_else(|| self.engines().into_iter().next())
    }

    pub fn set_default_engine(&mut self, id: &str) {
        self.state.default_engine = Some(id.to_owned());
        self.save();
    }

    pub fn add_custom_engine(&mut self, path: &Path) -> Result<EngineEntry, String> {
        let e = self.catalog.inspect_custom(path)?;
        if self.state.custom_engines.iter().any(|x| x.id == e.id) {
            return Err(format!("{} is already in the list", path.display()));
        }
        self.state.custom_engines.push(e.clone());
        self.save();
        self.log.push(format!("Added engine {}", e.label()));
        Ok(e)
    }

    pub fn remove_custom_engine(&mut self, id: &str) {
        if self.state.projects.iter().any(|p| p.engine == id) {
            self.log.push("Some projects use this engine: give them another engine first".into());
            return;
        }
        self.state.custom_engines.retain(|e| e.id != id);
        self.save();
    }

    /// Copy a built-in engine into a new custom engine folder (background); call
    /// `finish_custom_engine` when it is done.
    pub fn create_custom_engine(&mut self, from: &str, target: &Path) -> Result<Receiver<EngineEvent>, String> {
        let src = self.engine(from).ok_or("choose an engine to copy")?;
        self.catalog.create_custom(&src.path, target)
    }

    pub fn finish_custom_engine(&mut self, target: &Path) {
        if let Err(e) = self.add_custom_engine(target) {
            self.log.push(e);
        }
    }

    // ---- projects -----------------------------------------------------------------------------

    /// Projects, most recently opened first.
    pub fn projects(&self) -> Vec<ProjectEntry> {
        let mut v = self.state.projects.clone();
        v.sort_by(|a, b| b.last_opened.cmp(&a.last_opened).then(a.name.cmp(&b.name)));
        v
    }

    pub fn templates(&self) -> Vec<ProjectTemplate> {
        self.scaffolder.templates()
    }

    pub fn projects_folder(&self) -> PathBuf {
        self.state.projects_folder.clone().unwrap_or_else(|| {
            std::env::var_os("USERPROFILE").or_else(|| std::env::var_os("HOME")).map(PathBuf::from).unwrap_or_default().join("CocosProjects")
        })
    }

    pub fn create_project(&mut self, name: &str, location: &Path, template_id: &str, engine: &str) -> Result<PathBuf, String> {
        let name = name.trim();
        if name.is_empty() || name.contains(['/', '\\', ':', '*', '?', '"', '<', '>', '|']) {
            return Err("Give the project a name without / \\ : * ? \" < > |".into());
        }
        let template = self.templates().into_iter().find(|t| t.id == template_id).ok_or("choose a template")?;
        let folder = location.join(name);
        self.scaffolder.create(&folder, &template)?;
        self.state.projects_folder = Some(location.to_path_buf());
        self.state.projects.retain(|p| p.path != folder);
        self.state.projects.push(ProjectEntry { name: name.to_owned(), path: folder.clone(), engine: engine.to_owned(), last_opened: 0 });
        self.save();
        self.log.push(format!("Created {}", folder.display()));
        Ok(folder)
    }

    pub fn add_existing(&mut self, folder: &Path) -> Result<(), String> {
        if !self.scaffolder.is_project(folder) {
            return Err(format!("{} has no assets folder: it isn't a project", folder.display()));
        }
        if self.state.projects.iter().any(|p| p.path == folder) {
            return Err("That project is already in the list".into());
        }
        let name = folder.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_else(|| "project".into());
        let engine = self.default_engine().map(|e| e.id).unwrap_or_default();
        self.state.projects.push(ProjectEntry { name, path: folder.to_path_buf(), engine, last_opened: 0 });
        self.save();
        Ok(())
    }

    /// Forget a project (its files stay).
    pub fn remove_project(&mut self, folder: &Path) {
        self.state.projects.retain(|p| p.path != folder);
        self.save();
    }

    pub fn set_project_engine(&mut self, folder: &Path, engine: &str) {
        if let Some(p) = self.state.projects.iter_mut().find(|p| p.path == folder) {
            p.engine = engine.to_owned();
        }
        self.save();
    }

    /// Start the editor on a project with its engine.
    pub fn open_project(&mut self, folder: &Path) -> Result<(), String> {
        let p = self.state.projects.iter().find(|p| p.path == folder).cloned().ok_or("unknown project")?;
        let engine = self.engine(&p.engine).or_else(|| self.default_engine()).ok_or("No engine: install Cocos Creator or add a custom engine (Engines)")?;
        if !folder.is_dir() {
            return Err(format!("{} doesn't exist any more", folder.display()));
        }
        let editor = self.editor_program().ok_or("The editor program wasn't found: set it in Engines > Editor program")?;
        self.launcher.launch(&editor, folder, &engine.path)?;
        let known: Vec<String> = self.engines().into_iter().map(|e| e.id).collect();
        if let Some(e) = self.state.projects.iter_mut().find(|x| x.path == folder) {
            e.last_opened = now();
            if !known.contains(&e.engine) {
                e.engine = engine.id.clone();
            }
        }
        self.save();
        self.log.push(format!("Opened {} with {}", p.name, engine.label()));
        Ok(())
    }

    /// The editor program the Dashboard starts (configured, or found automatically).
    pub fn editor_program(&self) -> Option<PathBuf> {
        self.launcher.locate(self.state.editor_path.as_deref())
    }

    /// Remember which editor program to start (None: find it automatically).
    pub fn set_editor_program(&mut self, path: Option<PathBuf>) {
        self.state.editor_path = path.filter(|p| !p.as_os_str().is_empty());
        self.save();
    }

    pub fn reveal(&mut self, folder: &Path) {
        if let Err(e) = self.launcher.reveal(folder) {
            self.log.push(e);
        }
    }

}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::EngineSource;
    use std::cell::RefCell;
    use std::rc::Rc;

    #[derive(Default, Clone)]
    struct Mem(Rc<RefCell<DashboardState>>, Rc<RefCell<Vec<(PathBuf, PathBuf)>>>);
    impl DashboardStore for Mem {
        fn load(&self) -> DashboardState {
            self.0.borrow().clone()
        }
        fn save(&self, s: &DashboardState) -> Result<(), String> {
            *self.0.borrow_mut() = s.clone();
            Ok(())
        }
    }
    impl EngineCatalog for Mem {
        fn discover_builtin(&self) -> Vec<EngineEntry> {
            vec![EngineEntry { id: "builtin:3.8.8".into(), name: "cocos".into(), version: "3.8.8".into(), path: "C:/cc/engine".into(), source: EngineSource::Builtin }]
        }
        fn inspect_custom(&self, p: &Path) -> Result<EngineEntry, String> {
            Ok(EngineEntry { id: format!("custom:{}", p.display()), name: "mine".into(), version: "1".into(), path: p.into(), source: EngineSource::Custom })
        }
        fn create_custom(&self, _: &Path, _: &Path) -> Result<Receiver<EngineEvent>, String> {
            Err("not here".into())
        }
    }
    impl ProjectScaffolder for Mem {
        fn templates(&self) -> Vec<ProjectTemplate> {
            vec![ProjectTemplate { id: "empty".into(), name: "Empty".into(), description: String::new(), files: Default::default() }]
        }
        fn create(&self, _: &Path, _: &ProjectTemplate) -> Result<(), String> {
            Ok(())
        }
        fn is_project(&self, _: &Path) -> bool {
            true
        }
    }
    impl EditorLauncher for Mem {
        fn locate(&self, configured: Option<&Path>) -> Option<PathBuf> {
            Some(configured.map(Path::to_path_buf).unwrap_or_else(|| "editor.exe".into()))
        }
        fn launch(&self, _editor: &Path, p: &Path, e: &Path) -> Result<(), String> {
            self.1.borrow_mut().push((p.into(), e.into()));
            Ok(())
        }
        fn reveal(&self, _: &Path) -> Result<(), String> {
            Ok(())
        }
    }

    #[test]
    fn create_choose_engine_open() {
        let m = Mem::default();
        let mut d = DashboardService::new(Box::new(m.clone()), Box::new(m.clone()), Box::new(m.clone()), Box::new(m.clone()));
        let tmp = std::env::temp_dir();
        let folder = d.create_project("Game", &tmp, "empty", "builtin:3.8.8").unwrap();
        d.add_custom_engine(Path::new("D:/engine")).unwrap();
        d.set_project_engine(&folder, "custom:D:/engine");
        // Opening a project whose folder exists launches the editor with its engine.
        std::fs::create_dir_all(&folder).unwrap();
        d.open_project(&folder).unwrap();
        assert_eq!(m.1.borrow()[0], (folder.clone(), PathBuf::from("D:/engine")));
        assert!(m.0.borrow().projects[0].last_opened > 0, "saved");
        d.remove_custom_engine("custom:D:/engine");
        assert_eq!(d.engines().len(), 2, "in use: kept");
    }
}
