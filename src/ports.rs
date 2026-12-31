//! What the Dashboard needs from the outside world (implemented in `infra`).

use std::path::Path;
use std::sync::mpsc::Receiver;

use super::model::{DashboardState, EditorRelease, EngineEntry, ProjectTemplate};
use cocos_shared::engines::EngineEvent;

pub trait DashboardStore {
    fn load(&self) -> DashboardState;
    fn save(&self, state: &DashboardState) -> Result<(), String>;
}

pub trait EngineCatalog {
    /// Built-in engines of installed Cocos Creator versions.
    fn discover_builtin(&self) -> Vec<EngineEntry>;
    /// Read a custom engine folder (name and version from its package.json).
    fn inspect_custom(&self, path: &Path) -> Result<EngineEntry, String>;
    /// Copy `source` into a new custom engine folder `target`, in the background.
    fn create_custom(&self, source: &Path, target: &Path) -> Result<Receiver<EngineEvent>, String>;
}

pub trait ProjectScaffolder {
    fn templates(&self) -> Vec<ProjectTemplate>;
    /// Create a project folder from a template. Fails if the folder exists and isn't empty.
    fn create(&self, folder: &Path, template: &ProjectTemplate) -> Result<(), String>;
    /// Whether a folder looks like a project (has `assets/`).
    fn is_project(&self, folder: &Path) -> bool;
    fn identity(&self,folder:&Path)->Result<std::path::PathBuf,String>{Ok(folder.to_owned())}
    fn health(&self,project:&Path,engine:Option<&Path>)->cocos_shared::project_health::Health{cocos_shared::project_health::inspect(project,engine)}
}

pub trait EditorLauncher {
    /// The editor program to start: the configured one when it exists, else one found beside
    /// the Dashboard or in a sibling checkout of the editor repository.
    fn locate(&self, configured: Option<&Path>) -> Option<std::path::PathBuf>;
    /// Start the `editor` program on a project with an engine (the launch contract in cocos_shared::contract).
    fn launch(&self, editor: &Path, project: &Path, engine: &Path) -> Result<(), String>;
    /// Show a folder in the system file manager.
    fn reveal(&self, folder: &Path) -> Result<(), String>;
}

/// Fetches an editor without the Dashboard owning HTTP or git itself.
pub trait EditorInstaller {
    fn editors_root(&self) -> std::path::PathBuf;
    fn list_releases(&self) -> Result<Vec<EditorRelease>, String>;
    /// Download one asset into `dest_dir`. Returns the file path.
    fn download_release(
        &self,
        tag: &str,
        asset_name: &str,
        dest_dir: &Path,
    ) -> Result<std::path::PathBuf, String>;
    /// Clone or fast-forward the editor repository into `dest`.
    fn sync_git(&self, dest: &Path) -> Result<(), String>;
    /// Clone or fast-forward the engine repository into `dest`.
    fn start_engine_git(&self, dest: &Path) -> Result<Receiver<Result<(), String>>, String>;
    fn cargo_available(&self) -> bool;
    /// `cargo build --release` in `checkout`, on a background thread.
    fn start_build(&self, checkout: &Path) -> Result<Receiver<Result<(), String>>, String>;
}

/// Dashboard's own release source; independent of the editor installer.
pub trait DashboardUpdateSource {
    fn start_latest_stable(&self) -> Result<Receiver<Result<Option<super::update_model::DashboardRelease>, String>>, String>;
}
