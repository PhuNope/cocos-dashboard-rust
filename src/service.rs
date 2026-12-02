//! Dashboard use cases: projects (create, add, remove, choose engine, open) and engines
//! (discover built-in, add or create custom). The editor is only started from here.

use std::path::{Path, PathBuf};
use std::sync::mpsc::Receiver;

use super::model::{
    DashboardState, EditorOrigin, EditorRelease, EngineEntry, ManagedEditor, ProjectEntry,
    ProjectTemplate,
};
use super::ports::{
    DashboardStore, EditorInstaller, EditorLauncher, EngineCatalog, ProjectScaffolder,
};
use cocos_shared::engines::EngineEvent;

pub struct DashboardService {
    pub state: DashboardState,
    builtin: Vec<EngineEntry>,
    store: Box<dyn DashboardStore>,
    catalog: Box<dyn EngineCatalog>,
    scaffolder: Box<dyn ProjectScaffolder>,
    launcher: Box<dyn EditorLauncher>,
    installer: Box<dyn EditorInstaller>,
    /// Messages for the status line, newest last.
    pub log: Vec<String>,
}

fn now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

impl DashboardService {
    pub fn new(
        store: Box<dyn DashboardStore>,
        catalog: Box<dyn EngineCatalog>,
        scaffolder: Box<dyn ProjectScaffolder>,
        launcher: Box<dyn EditorLauncher>,
        installer: Box<dyn EditorInstaller>,
    ) -> Self {
        let state = store.load();
        let builtin = catalog.discover_builtin();
        Self {
            state,
            builtin,
            store,
            catalog,
            scaffolder,
            launcher,
            installer,
            log: Vec::new(),
        }
    }

    fn save(&mut self) {
        if let Err(e) = self.store.save(&self.state) {
            self.log.push(format!("Can't save the dashboard list: {e}"));
        }
    }

    // ---- engines ------------------------------------------------------------------------------

    /// Built-in engines first (newest first), then custom ones.
    pub fn engines(&self) -> Vec<EngineEntry> {
        self.builtin
            .iter()
            .chain(self.state.custom_engines.iter())
            .cloned()
            .collect()
    }

    pub fn engine(&self, id: &str) -> Option<EngineEntry> {
        self.engines().into_iter().find(|e| e.id == id)
    }

    pub fn default_engine(&self) -> Option<EngineEntry> {
        self.state
            .default_engine
            .as_deref()
            .and_then(|id| self.engine(id))
            .or_else(|| self.engines().into_iter().next())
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
            self.log
                .push("Some projects use this engine: give them another engine first".into());
            return;
        }
        self.state.custom_engines.retain(|e| e.id != id);
        self.save();
    }

    /// Copy a built-in engine into a new custom engine folder (background); call
    /// `finish_custom_engine` when it is done.
    pub fn create_custom_engine(
        &mut self,
        from: &str,
        target: &Path,
    ) -> Result<Receiver<EngineEvent>, String> {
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
            std::env::var_os("USERPROFILE")
                .or_else(|| std::env::var_os("HOME"))
                .map(PathBuf::from)
                .unwrap_or_default()
                .join("CocosProjects")
        })
    }

    pub fn create_project(
        &mut self,
        name: &str,
        location: &Path,
        template_id: &str,
        engine: &str,
    ) -> Result<PathBuf, String> {
        let name = name.trim();
        if name.is_empty() || name.contains(['/', '\\', ':', '*', '?', '"', '<', '>', '|']) {
            return Err("Give the project a name without / \\ : * ? \" < > |".into());
        }
        let template = self
            .templates()
            .into_iter()
            .find(|t| t.id == template_id)
            .ok_or("choose a template")?;
        let folder = location.join(name);
        self.scaffolder.create(&folder, &template)?;
        self.state.projects_folder = Some(location.to_path_buf());
        self.state.projects.retain(|p| p.path != folder);
        self.state.projects.push(ProjectEntry {
            name: name.to_owned(),
            path: folder.clone(),
            engine: engine.to_owned(),
            last_opened: 0,
        });
        self.save();
        self.log.push(format!("Created {}", folder.display()));
        Ok(folder)
    }

    pub fn add_existing(&mut self, folder: &Path) -> Result<(), String> {
        if !self.scaffolder.is_project(folder) {
            return Err(format!(
                "{} has no assets folder: it isn't a project",
                folder.display()
            ));
        }
        if self.state.projects.iter().any(|p| p.path == folder) {
            return Err("That project is already in the list".into());
        }
        let name = folder
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_else(|| "project".into());
        let engine = self.default_engine().map(|e| e.id).unwrap_or_default();
        self.state.projects.push(ProjectEntry {
            name,
            path: folder.to_path_buf(),
            engine,
            last_opened: 0,
        });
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
        let p = self
            .state
            .projects
            .iter()
            .find(|p| p.path == folder)
            .cloned()
            .ok_or("unknown project")?;
        let engine = self
            .engine(&p.engine)
            .or_else(|| self.default_engine())
            .ok_or("No engine: install Cocos Creator or add a custom engine (Engines)")?;
        if !folder.is_dir() {
            return Err(format!("{} doesn't exist any more", folder.display()));
        }
        let editor = self
            .editor_program()
            .ok_or("No editor yet. Choose a release, git main, or a custom folder.")?;
        self.launcher.launch(&editor, folder, &engine.path)?;
        let known: Vec<String> = self.engines().into_iter().map(|e| e.id).collect();
        if let Some(e) = self.state.projects.iter_mut().find(|x| x.path == folder) {
            e.last_opened = now();
            if !known.contains(&e.engine) {
                e.engine = engine.id.clone();
            }
        }
        self.save();
        self.log
            .push(format!("Opened {} with {}", p.name, engine.label()));
        Ok(())
    }

    /// The editor program Open starts: the active managed editor when its file exists,
    /// otherwise the saved path or one found beside the Dashboard.
    pub fn editor_program(&self) -> Option<PathBuf> {
        if let Some(ed) = self.active_managed()
            && ed.path.is_file()
        {
            return Some(ed.path.clone());
        }
        self.launcher.locate(self.state.editor_path.as_deref())
    }

    pub fn active_managed(&self) -> Option<&ManagedEditor> {
        let id = self.state.active_editor.as_deref()?;
        self.state.editors.iter().find(|e| e.id == id)
    }

    pub fn managed_editors(&self) -> &[ManagedEditor] {
        &self.state.editors
    }

    pub fn list_releases(&self) -> Result<Vec<EditorRelease>, String> {
        self.installer.list_releases()
    }

    /// Point at a folder that already contains the editor program. Nothing is copied.
    pub fn use_custom_folder(&mut self, folder: &Path) -> Result<ManagedEditor, String> {
        let exe = find_editor_exe(folder).ok_or_else(|| {
            format!("No editor program in {}. Point at cocos_editor_rs, or at a checkout with target/release or target/debug.", folder.display())
        })?;
        let label = folder
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| "folder".into());
        Ok(self.remember(EditorOrigin::Folder, label, String::new(), exe))
    }

    pub fn install_release(&mut self, tag: &str) -> Result<ManagedEditor, String> {
        let tag = tag.trim();
        if tag.is_empty() {
            return Err("Choose an editor version".into());
        }
        let rel = self
            .installer
            .list_releases()?
            .into_iter()
            .find(|r| r.tag == tag)
            .ok_or_else(|| format!("No release {tag} with an editor program for this OS"))?;
        let dir = self
            .installer
            .editors_root()
            .join("releases")
            .join(&rel.tag);
        let exe = self
            .installer
            .download_release(&rel.tag, &rel.asset_name, &dir)?;
        if !exe.is_file() {
            return Err("The download did not produce the editor program".into());
        }
        Ok(self.remember(EditorOrigin::Release, rel.tag.clone(), rel.tag, exe))
    }

    /// Clone or update git `main`. Does not build. Fails when the checkout has no release binary.
    pub fn install_git_latest(&mut self) -> Result<ManagedEditor, String> {
        let dir = self.git_checkout_dir();
        self.installer.sync_git(&dir)?;
        let exe = release_exe(&dir);
        if !exe.is_file() {
            return Err("Git main has no release binary yet. Use Build (needs cargo), or pick a release or a custom folder.".into());
        }
        Ok(self.remember(EditorOrigin::Git, "Git main".into(), "main".into(), exe))
    }

    pub fn start_git_build(&mut self) -> Result<Receiver<Result<(), String>>, String> {
        let dir = self.git_checkout_dir();
        if !dir.join(".git").is_dir() {
            return Err("Get git main first".into());
        }
        if !self.installer.cargo_available() {
            return Err(
                "cargo was not found. Install Rust, or pick a release or a custom folder.".into(),
            );
        }
        self.installer.start_build(&dir)
    }

    pub fn finish_git_build(
        &mut self,
        result: Result<(), String>,
    ) -> Result<ManagedEditor, String> {
        result?;
        let exe = release_exe(&self.git_checkout_dir());
        if !exe.is_file() {
            return Err("Build finished but the editor program is missing".into());
        }
        Ok(self.remember(EditorOrigin::Git, "Git main".into(), "main".into(), exe))
    }

    pub fn select_editor(&mut self, id: &str) -> Result<(), String> {
        let ed = self
            .state
            .editors
            .iter()
            .find(|e| e.id == id)
            .cloned()
            .ok_or_else(|| format!("unknown editor {id}"))?;
        if !ed.path.is_file() {
            return Err(format!(
                "{} is missing at {}",
                ed.source_label(),
                ed.path.display()
            ));
        }
        self.state.active_editor = Some(ed.id);
        self.state.editor_path = Some(ed.path);
        self.save();
        Ok(())
    }

    fn git_checkout_dir(&self) -> PathBuf {
        self.installer.editors_root().join("git-main")
    }

    fn remember(
        &mut self,
        origin: EditorOrigin,
        label: String,
        version: String,
        path: PathBuf,
    ) -> ManagedEditor {
        let id = match origin {
            EditorOrigin::Release => format!("release:{version}"),
            EditorOrigin::Git => "git:main".into(),
            EditorOrigin::Folder => format!("folder:{}", path.display()),
        };
        let ed = ManagedEditor {
            id: id.clone(),
            origin,
            label,
            path: path.clone(),
            version,
        };
        self.state.editors.retain(|e| e.id != id);
        self.state.editors.push(ed.clone());
        self.state.active_editor = Some(id);
        self.state.editor_path = Some(path);
        self.save();
        self.log.push(format!("Editor: {}", ed.source_label()));
        ed
    }

    pub fn reveal(&mut self, folder: &Path) {
        if let Err(e) = self.launcher.reveal(folder) {
            self.log.push(e);
        }
    }
}

fn release_exe(checkout: &Path) -> PathBuf {
    checkout
        .join("target")
        .join("release")
        .join(cocos_shared::contract::exe_name(
            cocos_shared::contract::EDITOR_PROGRAM,
        ))
}

/// The editor program in `folder`, or in `target/release` / `target/debug` of a checkout.
fn find_editor_exe(folder: &Path) -> Option<PathBuf> {
    let name = cocos_shared::contract::exe_name(cocos_shared::contract::EDITOR_PROGRAM);
    if folder.is_file()
        && folder
            .file_name()
            .is_some_and(|n| n == std::ffi::OsStr::new(&name))
    {
        return Some(folder.to_path_buf());
    }
    let direct = folder.join(&name);
    if direct.is_file() {
        return Some(direct);
    }
    for profile in ["release", "debug"] {
        let p = folder.join("target").join(profile).join(&name);
        if p.is_file() {
            return Some(p);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::EngineSource;
    use std::cell::RefCell;
    use std::rc::Rc;
    use std::sync::atomic::{AtomicU64, Ordering};

    static NEXT: AtomicU64 = AtomicU64::new(0);

    #[derive(Clone)]
    struct Mem {
        state: Rc<RefCell<DashboardState>>,
        launches: Rc<RefCell<Vec<(PathBuf, PathBuf)>>>,
        root: PathBuf,
        releases: Rc<RefCell<Vec<EditorRelease>>>,
        git_binary: Rc<RefCell<bool>>,
        cargo: Rc<RefCell<bool>>,
    }

    impl Default for Mem {
        fn default() -> Self {
            Self {
                state: Rc::default(),
                launches: Rc::default(),
                root: std::env::temp_dir().join(format!(
                    "dash-test-{}-{}",
                    std::process::id(),
                    NEXT.fetch_add(1, Ordering::Relaxed)
                )),
                releases: Rc::default(),
                git_binary: Rc::new(RefCell::new(false)),
                cargo: Rc::new(RefCell::new(false)),
            }
        }
    }

    impl DashboardStore for Mem {
        fn load(&self) -> DashboardState {
            self.state.borrow().clone()
        }
        fn save(&self, s: &DashboardState) -> Result<(), String> {
            *self.state.borrow_mut() = s.clone();
            Ok(())
        }
    }
    impl EngineCatalog for Mem {
        fn discover_builtin(&self) -> Vec<EngineEntry> {
            vec![EngineEntry {
                id: "builtin:3.8.8".into(),
                name: "cocos".into(),
                version: "3.8.8".into(),
                path: "C:/cc/engine".into(),
                source: EngineSource::Builtin,
            }]
        }
        fn inspect_custom(&self, p: &Path) -> Result<EngineEntry, String> {
            Ok(EngineEntry {
                id: format!("custom:{}", p.display()),
                name: "mine".into(),
                version: "1".into(),
                path: p.into(),
                source: EngineSource::Custom,
            })
        }
        fn create_custom(&self, _: &Path, _: &Path) -> Result<Receiver<EngineEvent>, String> {
            Err("not here".into())
        }
    }
    impl ProjectScaffolder for Mem {
        fn templates(&self) -> Vec<ProjectTemplate> {
            vec![ProjectTemplate {
                id: "empty".into(),
                name: "Empty".into(),
                description: String::new(),
                files: Default::default(),
            }]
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
            Some(
                configured
                    .map(Path::to_path_buf)
                    .unwrap_or_else(|| "editor.exe".into()),
            )
        }
        fn launch(&self, _editor: &Path, p: &Path, e: &Path) -> Result<(), String> {
            self.launches.borrow_mut().push((p.into(), e.into()));
            Ok(())
        }
        fn reveal(&self, _: &Path) -> Result<(), String> {
            Ok(())
        }
    }
    impl EditorInstaller for Mem {
        fn editors_root(&self) -> PathBuf {
            self.root.clone()
        }
        fn list_releases(&self) -> Result<Vec<EditorRelease>, String> {
            Ok(self.releases.borrow().clone())
        }
        fn download_release(
            &self,
            tag: &str,
            asset_name: &str,
            dest_dir: &Path,
        ) -> Result<PathBuf, String> {
            std::fs::create_dir_all(dest_dir).map_err(|e| e.to_string())?;
            let p = dest_dir.join(asset_name);
            std::fs::write(&p, tag).map_err(|e| e.to_string())?;
            Ok(p)
        }
        fn sync_git(&self, dest: &Path) -> Result<(), String> {
            std::fs::create_dir_all(dest.join(".git")).map_err(|e| e.to_string())?;
            if *self.git_binary.borrow() {
                let exe = release_exe(dest);
                if let Some(parent) = exe.parent() {
                    std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
                }
                std::fs::write(&exe, b"bin").map_err(|e| e.to_string())?;
            }
            Ok(())
        }
        fn cargo_available(&self) -> bool {
            *self.cargo.borrow()
        }
        fn start_build(&self, _: &Path) -> Result<Receiver<Result<(), String>>, String> {
            Err("not in the test".into())
        }
    }

    fn service(m: &Mem) -> DashboardService {
        DashboardService::new(
            Box::new(m.clone()),
            Box::new(m.clone()),
            Box::new(m.clone()),
            Box::new(m.clone()),
            Box::new(m.clone()),
        )
    }

    #[test]
    fn create_choose_engine_open() {
        let m = Mem::default();
        let mut d = service(&m);
        let tmp = std::env::temp_dir();
        let folder = d
            .create_project("Game", &tmp, "empty", "builtin:3.8.8")
            .unwrap();
        d.add_custom_engine(Path::new("D:/engine")).unwrap();
        d.set_project_engine(&folder, "custom:D:/engine");
        std::fs::create_dir_all(&folder).unwrap();
        d.open_project(&folder).unwrap();
        assert_eq!(
            m.launches.borrow()[0],
            (folder.clone(), PathBuf::from("D:/engine"))
        );
        assert!(m.state.borrow().projects[0].last_opened > 0, "saved");
        d.remove_custom_engine("custom:D:/engine");
        assert_eq!(d.engines().len(), 2, "in use: kept");
    }

    #[test]
    fn old_dashboard_json_still_loads() {
        let s: DashboardState = serde_json::from_str(r#"{"editor_path":"C:/editor.exe"}"#).unwrap();
        assert!(s.editors.is_empty());
        assert!(s.active_editor.is_none());
        assert_eq!(s.editor_path.unwrap(), PathBuf::from("C:/editor.exe"));
    }

    #[test]
    fn custom_folder_release_and_git() {
        let m = Mem::default();
        let mut d = service(&m);
        assert!(d.use_custom_folder(Path::new("/missing")).is_err());

        let dir = m.root.join("custom");
        std::fs::create_dir_all(&dir).unwrap();
        let exe = dir.join(cocos_shared::contract::exe_name(
            cocos_shared::contract::EDITOR_PROGRAM,
        ));
        std::fs::write(&exe, b"x").unwrap();
        let ed = d.use_custom_folder(&dir).unwrap();
        assert_eq!(d.editor_program().unwrap(), exe);
        assert_eq!(ed.origin, EditorOrigin::Folder);

        m.releases.borrow_mut().push(EditorRelease {
            tag: "v0.1.0".into(),
            asset_name: cocos_shared::contract::exe_name(cocos_shared::contract::EDITOR_PROGRAM),
        });
        let rel = d.install_release("v0.1.0").unwrap();
        assert!(rel.path.is_file());
        assert_eq!(d.active_managed().unwrap().id, "release:v0.1.0");
        assert!(d.install_release("v9").is_err());

        assert!(d.install_git_latest().is_err(), "no binary yet");
        assert!(
            d.active_managed().unwrap().origin == EditorOrigin::Release,
            "failed git install does not replace the active editor"
        );
        *m.git_binary.borrow_mut() = true;
        let git = d.install_git_latest().unwrap();
        assert_eq!(git.id, "git:main");
        assert!(d.start_git_build().is_err(), "cargo is absent");
    }
}
