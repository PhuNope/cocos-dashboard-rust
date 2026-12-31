//! Dashboard adapters: a JSON file for its list, Cocos Creator discovery for built-in engines,
//! templates from data, and starting the editor program.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::mpsc::Receiver;

use super::model::{DashboardState, EditorRelease, EngineEntry, EngineSource, ProjectTemplate};
use super::ports::{
    DashboardStore, EditorInstaller, EditorLauncher, EngineCatalog, ProjectScaffolder,
};
use cocos_shared::contract::{self, EditorArgs};
use cocos_shared::engines::{
    EngineEvent, inspect_custom_engine, installed_creators, start_engine_setup,
};

const TEMPLATES: &str = include_str!("../data/templates.json");

/// `dashboard.json` in the settings folder shared with the editor (`%APPDATA%/cocos-editor-rs`).
pub struct JsonDashboardStore {
    pub file: PathBuf,
}

impl JsonDashboardStore {
    pub fn default_location() -> Self {
        Self {
            file: contract::config_dir().join("dashboard.json"),
        }
    }
}

impl DashboardStore for JsonDashboardStore {
    fn load(&self) -> DashboardState {
        fs::read_to_string(&self.file)
            .ok()
            .and_then(|t| serde_json::from_str(&t).ok())
            .unwrap_or_default()
    }

    fn save(&self, s: &DashboardState) -> Result<(), String> {
        if let Some(d) = self.file.parent() {
            fs::create_dir_all(d).map_err(|e| e.to_string())?;
        }
        use std::io::Write;
        let baseline=match fs::symlink_metadata(&self.file){
            Ok(m) if m.file_type().is_file()&&m.len()<=4*1024*1024=>Some(fs::read(&self.file).map_err(|e|e.to_string())?),
            Ok(_)=>return Err("Dashboard catalog is not a bounded regular file".into()),
            Err(e) if e.kind()==std::io::ErrorKind::NotFound=>None,
            Err(e)=>return Err(e.to_string())
        };
        let mut data=match &baseline{
            Some(bytes)=>serde_json::from_slice::<serde_json::Value>(bytes).map_err(|_|"Invalid existing dashboard catalog; preserve file")?,
            None=>serde_json::json!({})
        };
        let known=serde_json::to_value(s).map_err(|e|e.to_string())?;
        let object=data.as_object_mut().ok_or("Existing Dashboard catalog is not an object")?;
        for (key,value) in known.as_object().ok_or("Invalid Dashboard state")?{object.insert(key.clone(),value.clone());}
        let bytes=serde_json::to_vec_pretty(&data).map_err(|e|e.to_string())?;
        if bytes.len()>4*1024*1024{return Err("Dashboard state exceeds 4 MiB".into())}
        let nonce=std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_nanos();
        let tmp=self.file.with_extension(format!("{}.{}.tmp",std::process::id(),nonce));
        let mut created=false;
        let result=(||{
            let mut f=fs::OpenOptions::new().create_new(true).write(true).open(&tmp).map_err(|e|e.to_string())?;created=true;
            f.write_all(&bytes).and_then(|_|f.sync_all()).map_err(|e|e.to_string())?;drop(f);
            let current=match fs::read(&self.file){Ok(b)=>Some(b),Err(e)if e.kind()==std::io::ErrorKind::NotFound=>None,Err(e)=>return Err(e.to_string())};
            if current!=baseline{return Err("Dashboard catalog changed while saving".into())}
            fs::rename(&tmp,&self.file).map_err(|e|e.to_string())
        })();
        if result.is_err()&&created{let _=fs::remove_file(&tmp);}result
    }
}

pub struct CreatorEngineCatalog;

impl EngineCatalog for CreatorEngineCatalog {
    fn discover_builtin(&self) -> Vec<EngineEntry> {
        installed_creators(&[])
            .into_iter()
            .map(|c| EngineEntry {
                id: format!("builtin:{}", c.version),
                name: "Cocos Creator".into(),
                version: c.version,
                path: c.engine,
                source: EngineSource::Builtin,
            })
            .collect()
    }

    fn inspect_custom(&self, path: &Path) -> Result<EngineEntry, String> {
        let (name, version) = inspect_custom_engine(path)?;
        Ok(EngineEntry {
            id: format!("custom:{}", path.display()),
            name,
            version,
            path: path.to_path_buf(),
            source: EngineSource::Custom,
        })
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
        if folder.exists()
            && fs::read_dir(folder)
                .map(|mut r| r.next().is_some())
                .unwrap_or(false)
        {
            return Err(format!(
                "{} already exists and isn't empty",
                folder.display()
            ));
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

    fn identity(&self,folder:&Path)->Result<PathBuf,String>{folder.canonicalize().map_err(|e|e.to_string())}
    fn is_project(&self, folder: &Path) -> bool {
        folder.join("assets").is_dir()
    }
}

/// Arguments Open passes to the editor. Kept beside the spawn so a test can match
/// `cocos_shared::contract::EditorArgs` without starting a process.
pub fn editor_launch_args(project: &Path, engine: &Path) -> Vec<std::ffi::OsString> {
    EditorArgs {
        project: Some(project.to_path_buf()),
        engine: Some(engine.to_path_buf()),
        from_dashboard: true,
    }
    .to_args()
}

/// Starts the editor program with the launch contract (cocos_shared::contract).
pub struct ProcessEditorLauncher;

impl EditorLauncher for ProcessEditorLauncher {
    fn locate(&self, configured: Option<&Path>) -> Option<PathBuf> {
        configured
            .filter(|p| p.is_file())
            .map(Path::to_path_buf)
            .or_else(|| contract::locate_program(contract::EDITOR_PROGRAM, contract::EDITOR_REPO))
    }

    fn launch(&self, editor: &Path, project: &Path, engine: &Path) -> Result<(), String> {
        if !editor.is_file() {
            return Err(format!(
                "The editor program wasn't found at {}",
                editor.display()
            ));
        }
        let args = editor_launch_args(project, engine);
        Command::new(editor)
            .args(args)
            .spawn()
            .map(|_| ())
            .map_err(|e| e.to_string())
    }

    fn reveal(&self, folder: &Path) -> Result<(), String> {
        cocos_shared::os::open_folder(folder)
    }
}

/// The editor repository's sample project, found above the editor program
/// (`<editor repo>/target/debug/cocos_editor_rs` -> `<editor repo>/sample-project`).
pub fn sample_project_near(editor: &Path) -> Option<PathBuf> {
    editor
        .ancestors()
        .skip(1)
        .take(5)
        .map(|a| a.join("sample-project"))
        .find(|p| p.join("assets").is_dir())
}

const EDITOR_GIT: &str = "https://github.com/PhuNope/cocos-editor-rust.git";
const ENGINE_GIT: &str = "https://github.com/PhuNope/cc-engine-custom.git";
const EDITOR_RELEASES: &str = "https://api.github.com/repos/PhuNope/cocos-editor-rust/releases";

/// Downloads a tagged editor, or clones `main`, into the shared settings folder.
pub struct GitHubEditorInstaller;

impl EditorInstaller for GitHubEditorInstaller {
    fn editors_root(&self) -> PathBuf {
        contract::config_dir().join("editors")
    }

    fn list_releases(&self) -> Result<Vec<EditorRelease>, String> {
        let body = curl_text(EDITOR_RELEASES)?;
        let raw: Vec<GhRelease> =
            serde_json::from_str(&body).map_err(|e| format!("editor releases: {e}"))?;
        let want = contract::exe_name(contract::EDITOR_PROGRAM);
        Ok(raw
            .into_iter()
            .filter_map(|r| {
                let asset = r.assets.into_iter().find(|a| a.name == want)?;
                Some(EditorRelease {
                    tag: r.tag_name,
                    asset_name: asset.name,
                })
            })
            .collect())
    }

    fn download_release(
        &self,
        tag: &str,
        asset_name: &str,
        dest_dir: &Path,
    ) -> Result<PathBuf, String> {
        if asset_name != contract::exe_name(contract::EDITOR_PROGRAM) {
            return Err(format!("{asset_name} is not the editor program"));
        }
        fs::create_dir_all(dest_dir).map_err(|e| e.to_string())?;
        let dest = dest_dir.join(asset_name);
        let url = format!(
            "https://github.com/PhuNope/cocos-editor-rust/releases/download/{tag}/{asset_name}"
        );
        let status = Command::new("curl")
            .args(["-fL", "--retry", "2", "-o"])
            .arg(&dest)
            .arg(&url)
            .status()
            .map_err(|e| format!("curl: {e}"))?;
        if !status.success() {
            let _ = fs::remove_file(&dest);
            return Err(format!("download of {tag} failed ({status})"));
        }
        Ok(dest)
    }

    fn sync_git(&self, dest: &Path) -> Result<(), String> {
        if dest.join(".git").is_dir() {
            return git_ok(Command::new("git").arg("-C").arg(dest).args([
                "pull",
                "--ff-only",
                "origin",
                "main",
            ]));
        }
        if dest.exists()
            && fs::read_dir(dest)
                .map(|mut r| r.next().is_some())
                .unwrap_or(false)
        {
            return Err(format!(
                "{} exists and is not an editor checkout",
                dest.display()
            ));
        }
        if let Some(parent) = dest.parent() {
            fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        git_ok(
            Command::new("git")
                .args(["clone", "--depth", "1", "--branch", "main", EDITOR_GIT])
                .arg(dest),
        )
    }

    fn start_engine_git(&self, dest: &Path) -> Result<std::sync::mpsc::Receiver<Result<(), String>>, String> {
        let dest = dest.to_path_buf();
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let _ = tx.send(sync_engine_checkout(&dest));
        });
        Ok(rx)
    }

    fn cargo_available(&self) -> bool {
        Command::new("cargo")
            .arg("--version")
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false)
    }

    fn start_build(
        &self,
        checkout: &Path,
    ) -> Result<std::sync::mpsc::Receiver<Result<(), String>>, String> {
        let dir = checkout.to_path_buf();
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let result = Command::new("cargo")
                .args(["build", "--release"])
                .current_dir(&dir)
                .status()
                .map_err(|e| format!("cargo: {e}"))
                .and_then(|s| {
                    if s.success() {
                        Ok(())
                    } else {
                        Err(format!("cargo build --release failed ({s})"))
                    }
                });
            let _ = tx.send(result);
        });
        Ok(rx)
    }
}

#[derive(serde::Deserialize)]
struct GhRelease {
    tag_name: String,
    assets: Vec<GhAsset>,
}

#[derive(serde::Deserialize)]
struct GhAsset {
    name: String,
}

fn curl_text(url: &str) -> Result<String, String> {
    let out = Command::new("curl")
        .args([
            "-fsSL",
            "-H",
            "Accept: application/vnd.github+json",
            "-H",
            "User-Agent: cocos-dashboard",
            url,
        ])
        .output()
        .map_err(|e| format!("curl is required to reach GitHub ({e})"))?;
    if !out.status.success() {
        return Err(format!(
            "GitHub: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        ));
    }
    String::from_utf8(out.stdout).map_err(|e| e.to_string())
}

fn sync_engine_checkout(dest: &Path) -> Result<(), String> {
    if dest.join(".git").is_dir() {
        let remote = Command::new("git").arg("-C").arg(dest)
            .args(["remote", "get-url", "origin"]).output()
            .map_err(|e| format!("git: {e}"))?;
        if !remote.status.success() || String::from_utf8_lossy(&remote.stdout).trim() != ENGINE_GIT {
            return Err(format!("{} is not the managed engine checkout", dest.display()));
        }
        let branch = Command::new("git").arg("-C").arg(dest)
            .args(["branch", "--show-current"]).output()
            .map_err(|e| format!("git: {e}"))?;
        if !branch.status.success() || String::from_utf8_lossy(&branch.stdout).trim() != "main" {
            return Err("Switch the managed engine checkout to main before updating".into());
        }
        return git_ok(Command::new("git").arg("-C").arg(dest)
            .args(["pull", "--ff-only", "origin", "main"]));
    }
    if dest.exists() {
        let mut entries = fs::read_dir(dest).map_err(|e| e.to_string())?;
        if entries.next().is_some() {
            return Err(format!("{} exists and is not an engine checkout", dest.display()));
        }
    }
    if let Some(parent) = dest.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    git_ok(Command::new("git")
        .args(["clone", "--depth", "1", "--branch", "main", ENGINE_GIT])
        .arg(dest))
}

fn git_ok(cmd: &mut Command) -> Result<(), String> {
    let out = cmd.output().map_err(|e| format!("git: {e}"))?;
    if out.status.success() {
        Ok(())
    } else {
        Err(format!(
            "git: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn launch_args_match_editor_contract() {
        let project = Path::new("/work/game");
        let engine = Path::new("/work/engine");
        let args = editor_launch_args(project, engine);
        let expected = EditorArgs {
            project: Some(project.into()),
            engine: Some(engine.into()),
            from_dashboard: true,
        }
        .to_args();
        assert_eq!(args, expected);
        let text: Vec<String> = args
            .iter()
            .map(|s| s.to_string_lossy().into_owned())
            .collect();
        assert_eq!(
            text,
            vec![
                "--project".to_owned(),
                project.display().to_string(),
                "--engine".to_owned(),
                engine.display().to_string(),
                "--from-dashboard".to_owned(),
            ]
        );
        let parsed = EditorArgs::parse(&text);
        assert_eq!(parsed.project.as_deref(), Some(project));
        assert_eq!(parsed.engine.as_deref(), Some(engine));
        assert!(parsed.from_dashboard);
    }
}
