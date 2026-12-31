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

    fn managed_engine_dir(&self) -> PathBuf {
        self.installer.editors_root().join("engine-main")
    }

    /// Start cloning or updating the managed engine without blocking the UI.
    pub fn install_engine_from_git(&self) -> Result<Receiver<Result<(), String>>, String> {
        self.installer.start_engine_git(&self.managed_engine_dir())
    }

    /// Register the engine only after the worker succeeds; refresh existing metadata on update.
    pub fn finish_engine_from_git(&mut self, result: Result<(), String>) -> Result<EngineEntry, String> {
        result?;
        let entry = self.catalog.inspect_custom(&self.managed_engine_dir())?;
        let mut next = self.state.clone();
        register_git_engine(&mut next, &entry);
        self.store.save(&next)?;
        self.state = next;
        self.log.push(format!("Engine from git: {}", entry.label()));
        Ok(entry)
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
        v.sort_by(|a, b| b.favorite.cmp(&a.favorite).then(b.last_opened.cmp(&a.last_opened)).then(a.name.cmp(&b.name)));
        v
    }

    pub fn project_rows(&self,filter:usize,query:&str)->Vec<ProjectEntry>{
        let q=query.trim().to_lowercase();
        let mut rows:Vec<_>=self.projects().into_iter().filter(|p|(filter==0||filter==1&&p.last_opened>0||filter==2&&p.favorite)
            &&(q.is_empty()||p.name.to_lowercase().contains(&q)||p.path.to_string_lossy().to_lowercase().contains(&q))).collect();
        if filter==1{rows.sort_by(|a,b|b.last_opened.cmp(&a.last_opened).then(a.name.cmp(&b.name)));}
        rows
    }
    pub fn project_health(&self, folder:&Path)->Result<cocos_shared::project_health::Health,String>{
        let p=self.state.projects.iter().find(|p|p.path==folder).ok_or("Unknown project")?;
        let engine=self.engine(&p.engine);
        let mut h=self.scaffolder.health(folder,engine.as_ref().map(|e|e.path.as_path()));
        if engine.is_none(){h.add("error","Engine","Assigned engine is unavailable. Choose a replacement explicitly.");}
        if self.editor_program().is_none(){h.add("error","Editor","No available Editor executable");}
        Ok(h)
    }
    pub fn toggle_favorite(&mut self,folder:&Path)->Result<bool,String>{
        let mut next=self.state.clone();let p=next.projects.iter_mut().find(|p|p.path==folder).ok_or("Unknown project")?;
        p.favorite=!p.favorite;let flag=p.favorite;
        self.store.save(&next)?;self.state=next;Ok(flag)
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
        if self.engine(engine).is_none(){return Err("Choose an installed engine before creating a project".into())}
        let folder = location.join(name);
        self.scaffolder.create(&folder, &template)?;
        let folder=self.scaffolder.identity(&folder)?;
        self.state.projects_folder = Some(location.to_path_buf());
        self.state.projects.retain(|p| p.path != folder);
        self.state.projects.push(ProjectEntry {
            name: name.to_owned(),
            path: folder.clone(),
            engine: engine.to_owned(),
            last_opened: 0,
            favorite:false,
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
        let identity=self.scaffolder.identity(folder)?;
        if self.state.projects.iter().any(|p|self.scaffolder.identity(&p.path).ok().as_ref()==Some(&identity)||p.path==identity){
            return Err("That project is already in the list".into());
        }
        let folder=identity.as_path();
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
            favorite:false,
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
        if self.engine(engine).is_none(){self.log.push("Choose an installed engine".into());return;}
        let mut next=self.state.clone();
        if let Some(p)=next.projects.iter_mut().find(|p|p.path==folder){
            p.engine=engine.to_owned();
            match self.store.save(&next){Ok(())=>self.state=next,Err(e)=>self.log.push(format!("Engine assignment not saved: {e}"))}
        }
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
            .ok_or("Assigned engine unavailable; explicitly choose a replacement in the project card")?;
        let health=self.project_health(folder)?;
        if health.blocked(){return Err(health.findings.iter().filter(|f|f.level=="error").map(|f|f.message.as_str()).collect::<Vec<_>>().join("; "))}
        for finding in health.findings.iter().filter(|f|f.level=="warning"){self.log.push(format!("{}: {}",finding.area,finding.message));}
        if !folder.is_dir() {
            return Err(format!("{} doesn't exist any more", folder.display()));
        }
        let editor = self
            .editor_program()
            .ok_or("No editor yet. Choose a release, git main, or a custom folder.")?;
        self.launcher.launch(&editor, folder, &engine.path)?;
        if let Some(e) = self.state.projects.iter_mut().find(|x| x.path == folder) {
            e.last_opened = now();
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

fn register_git_engine(state: &mut DashboardState, entry: &EngineEntry) {
    if let Some(existing) = state.custom_engines.iter_mut().find(|e| e.id == entry.id) {
        *existing = entry.clone();
    } else {
        state.custom_engines.push(entry.clone());
    }
    if state.default_engine.is_none() {
        state.default_engine = Some(entry.id.clone());
    }
}

#[cfg(test)]
mod git_engine_tests {
    use super::*;
    use crate::model::EngineSource;

    fn engine(version: &str) -> EngineEntry {
        EngineEntry {
            id: "custom:managed".into(),
            name: "custom".into(),
            version: version.into(),
            path: PathBuf::from("engine-main"),
            source: EngineSource::Custom,
        }
    }

    #[test]
    fn first_install_selects_default() {
        let mut state = DashboardState::default();
        register_git_engine(&mut state, &engine("3.8.8"));
        assert_eq!(state.default_engine.as_deref(), Some("custom:managed"));
        assert_eq!(state.custom_engines.len(), 1);
    }

    #[test]
    fn update_refreshes_metadata_without_duplicate_or_default_change() {
        let mut state = DashboardState { default_engine: Some("builtin:other".into()), ..Default::default() };
        register_git_engine(&mut state, &engine("3.8.8"));
        register_git_engine(&mut state, &engine("3.8.9"));
        assert_eq!(state.custom_engines.len(), 1);
        assert_eq!(state.custom_engines[0].version, "3.8.9");
        assert_eq!(state.default_engine.as_deref(), Some("builtin:other"));
    }
}

#[cfg(test)]
mod gd17_tests{
    use super::*;
    use std::{cell::RefCell,rc::Rc,fs};
    use crate::{infra::{JsonDashboardStore,DataScaffolder,GitHubEditorInstaller},model::EngineSource};
    struct Known(EngineEntry);
    impl EngineCatalog for Known{
        fn discover_builtin(&self)->Vec<EngineEntry>{vec![self.0.clone()]}
        fn inspect_custom(&self,_:&Path)->Result<EngineEntry,String>{Ok(self.0.clone())}
        fn create_custom(&self,_:&Path,_:&Path)->Result<Receiver<EngineEvent>,String>{Err("not used".into())}
    }
    struct Launcher(Rc<RefCell<Vec<PathBuf>>>);
    impl EditorLauncher for Launcher{
        fn locate(&self,_:Option<&Path>)->Option<PathBuf>{Some("fixture-editor.exe".into())}
        fn launch(&self,_:&Path,_:&Path,engine:&Path)->Result<(),String>{self.0.borrow_mut().push(engine.to_owned());Ok(())}
        fn reveal(&self,_:&Path)->Result<(),String>{Ok(())}
    }
    #[test]fn gd17_projects_favorite_recent_identity_and_missing_engine_never_fallback(){
        let root=std::env::temp_dir().join(format!("dashboard-gd17-{}-{}",std::process::id(),std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));
        fs::create_dir(&root).unwrap();struct Cleanup(PathBuf);impl Drop for Cleanup{fn drop(&mut self){let _=fs::remove_dir_all(&self.0);}}let _clean=Cleanup(root.clone());
        let engine=root.join("engine");fs::create_dir_all(engine.join("cocos")).unwrap();fs::write(engine.join("package.json"),r#"{"version":"3.8.8"}"#).unwrap();
        let a=root.join("A");let b=root.join("B");for p in [&a,&b]{fs::create_dir_all(p.join("assets")).unwrap();}
        let known=EngineEntry{id:"builtin:3.8.8".into(),name:"Fixture".into(),version:"3.8.8".into(),path:engine.clone(),source:EngineSource::Builtin};
        let store=JsonDashboardStore{file:root.join("dashboard.json")};let launches=Rc::new(RefCell::new(vec![]));
        let mut svc=DashboardService::new(Box::new(store),Box::new(Known(known.clone())),Box::new(DataScaffolder),Box::new(Launcher(launches.clone())),Box::new(GitHubEditorInstaller));
        svc.add_existing(&a).unwrap();svc.add_existing(&b).unwrap();assert!(svc.add_existing(&a.join(".")).is_err());
        let a=a.canonicalize().unwrap();let b=b.canonicalize().unwrap();
        svc.toggle_favorite(&a).unwrap();assert_eq!(svc.project_rows(2,"")[0].path,a);
        svc.state.projects.iter_mut().find(|p|p.path==a).unwrap().engine="missing".into();
        assert!(svc.project_health(&a).unwrap().blocked());assert!(svc.open_project(&a).is_err());assert!(launches.borrow().is_empty());
        svc.set_project_engine(&a,&known.id);assert!(!svc.project_health(&a).unwrap().blocked());
        svc.open_project(&b).unwrap();assert_eq!(&*launches.borrow(),&[engine]);assert_eq!(svc.project_rows(1,"")[0].path,b);
        let saved=JsonDashboardStore{file:root.join("dashboard.json")}.load();assert!(saved.projects.iter().any(|p|p.path==a&&p.favorite));
    }
}
