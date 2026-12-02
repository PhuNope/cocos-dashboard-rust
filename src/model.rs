//! Dashboard data: the projects it knows and the engines they can use. Pure data.

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum EngineSource {
    /// The engine shipped with an installed Cocos Creator (read-only).
    Builtin,
    /// A custom engine folder (its own repository), added or created in the Dashboard.
    Custom,
}

/// One engine version a project can use.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct EngineEntry {
    /// Stable id: `builtin:<version>` or `custom:<folder>`.
    pub id: String,
    pub name: String,
    pub version: String,
    pub path: PathBuf,
    pub source: EngineSource,
}

impl EngineEntry {
    pub fn label(&self) -> String {
        match self.source {
            EngineSource::Builtin => format!("Cocos Creator {} (built-in)", self.version),
            EngineSource::Custom => format!("{} {} (custom)", self.name, self.version),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ProjectEntry {
    pub name: String,
    pub path: PathBuf,
    /// Engine id the project opens with.
    pub engine: String,
    /// Seconds since 1970 of the last open; 0 = never.
    #[serde(default)]
    pub last_opened: u64,
}

/// Everything the Dashboard remembers between runs.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct DashboardState {
    #[serde(default)]
    pub projects: Vec<ProjectEntry>,
    /// Custom engines added or created here (built-in ones are discovered each start).
    #[serde(default)]
    pub custom_engines: Vec<EngineEntry>,
    /// Engine id preselected for new projects.
    #[serde(default)]
    pub default_engine: Option<String>,
    /// Folder new projects go in by default.
    #[serde(default)]
    pub projects_folder: Option<PathBuf>,
    /// The editor program to start; None finds it beside the Dashboard or in a sibling
    /// checkout of the editor repository (cocos_shared::contract::locate_program).
    #[serde(default)]
    pub editor_path: Option<PathBuf>,
}

/// A project template (data/templates.json): files written into the new project.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ProjectTemplate {
    pub id: String,
    pub name: String,
    pub description: String,
    /// Relative path -> file contents.
    pub files: std::collections::BTreeMap<String, String>,
}
