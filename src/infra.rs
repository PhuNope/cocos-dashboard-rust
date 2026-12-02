//! Dashboard adapters: a JSON file for its list, Cocos Creator discovery for built-in engines,
//! templates from data, and starting the editor program.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::mpsc::Receiver;

use super::model::{DashboardState, EngineEntry, EngineSource, ProjectTemplate};
use super::ports::{DashboardStore, EditorLauncher, EngineCatalog, ProjectScaffolder};
use cocos_shared::contract::{self, EditorArgs};
use cocos_shared::engines::{EngineEvent, inspect_custom_engine, installed_creators, start_engine_setup};

const TEMPLATES: &str = include_str!("../data/templates.json");

/// `dashboard.json` in the settings folder shared with the editor (`%APPDATA%/cocos-editor-rs`).
pub struct JsonDashboardStore {
    pub file: PathBuf,
}

impl JsonDashboardStore {
    pub fn default_location() -> Self {
        Self { file: contract::config_dir().join("dashboard.json") }
    }
}

impl DashboardStore for JsonDashboardStore {
    fn load(&self) -> DashboardState {
        fs::read_to_string(&self.file).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
    }

    fn save(&self, s: &DashboardState) -> Result<(), String> {
        if let Some(d) = self.file.parent() {
            fs::create_dir_all(d).map_err(|e| e.to_string())?;
        }
        let tmp = self.file.with_extension("json.tmp");
        fs::write(&tmp, serde_json::to_string_pretty(s).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
        fs::rename(&tmp, &self.file).map_err(|e| e.to_string())
    }
}

pub struct CreatorEngineCatalog;

impl EngineCatalog for CreatorEngineCatalog {
    fn discover_builtin(&self) -> Vec<EngineEntry> {
        installed_creators(&[])
            .into_iter()
            .map(|c| EngineEntry { id: format!("builtin:{}", c.version), name: "Cocos Creator".into(), version: c.version, path: c.engine, source: EngineSource::Builtin })
            .collect()
    }

    fn inspect_custom(&self, path: &Path) -> Result<EngineEntry, String> {
        let (name, version) = inspect_custom_engine(path)?;
        Ok(EngineEntry { id: format!("custom:{}", path.display()), name, version, path: path.to_path_buf(), source: EngineSource::Custom })
    }

    fn create_custom(&self, source: &Path, target: &Path) -> Result<Receiver<EngineEvent>, String> {
        start_engine_setup(Some(source), target)
    }
}

pub struct DataScaffolder;

impl ProjectScaffolder for DataScaffolder {
    fn templates(&self) -> Vec<ProjectTemplate> {
        serde_json::from_str(TEMPLATES).unwrap_or_default()
    }

    fn create(&self, folder: &Path, t: &ProjectTemplate) -> Result<(), String> {
        if folder.exists() && fs::read_dir(folder).map(|mut r| r.next().is_some()).unwrap_or(false) {
            return Err(format!("{} already exists and isn't empty", folder.display()));
        }
        fs::create_dir_all(folder.join("assets")).map_err(|e| e.to_string())?;
        for (rel, text) in &t.files {
            if rel.split('/').any(|s| s == "..") {
                return Err(format!("template file {rel} leaves the project"));
            }
            let p = folder.join(rel);
            if let Some(d) = p.parent() {
                fs::create_dir_all(d).map_err(|e| e.to_string())?;
            }
            fs::write(&p, text).map_err(|e| format!("{}: {e}", p.display()))?;
        }
        Ok(())
    }

    fn is_project(&self, folder: &Path) -> bool {
        folder.join("assets").is_dir()
    }
}

/// Starts the editor program with the launch contract (cocos_shared::contract).
pub struct ProcessEditorLauncher;

impl EditorLauncher for ProcessEditorLauncher {
    fn locate(&self, configured: Option<&Path>) -> Option<PathBuf> {
        configured.filter(|p| p.is_file()).map(Path::to_path_buf).or_else(|| contract::locate_program(contract::EDITOR_PROGRAM, contract::EDITOR_REPO))
    }

    fn launch(&self, editor: &Path, project: &Path, engine: &Path) -> Result<(), String> {
        if !editor.is_file() {
            return Err(format!("The editor program wasn't found at {}", editor.display()));
        }
        let args = EditorArgs { project: Some(project.to_path_buf()), engine: Some(engine.to_path_buf()), from_dashboard: true };
        Command::new(editor).args(args.to_args()).spawn().map(|_| ()).map_err(|e| e.to_string())
    }

    fn reveal(&self, folder: &Path) -> Result<(), String> {
        cocos_shared::os::open_folder(folder)
    }
}

/// The editor repository's sample project, found above the editor program
/// (`<editor repo>/target/debug/cocos_editor_rs` -> `<editor repo>/sample-project`).
pub fn sample_project_near(editor: &Path) -> Option<PathBuf> {
    editor.ancestors().skip(1).take(5).map(|a| a.join("sample-project")).find(|p| p.join("assets").is_dir())
}
