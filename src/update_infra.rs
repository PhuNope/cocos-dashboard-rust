//! GitHub release adapter for Dashboard itself, separate from EditorInstaller.
use std::{process::Command, sync::mpsc::{self, Receiver}};
use super::{ports::DashboardUpdateSource, update_model::DashboardRelease};

const LATEST: &str = "https://api.github.com/repos/PhuNope/cocos-dashboard-rust/releases/latest";

pub struct GitHubDashboardUpdates;

impl DashboardUpdateSource for GitHubDashboardUpdates {
    fn start_latest_stable(&self) -> Result<Receiver<Result<Option<DashboardRelease>, String>>, String> {
        let (tx, rx) = mpsc::channel();
        std::thread::Builder::new().name("dashboard-update-check".into())
            .spawn(move || { let _ = tx.send(fetch_latest()); }).map_err(|e| e.to_string())?;
        Ok(rx)
    }
}

fn fetch_latest() -> Result<Option<DashboardRelease>, String> {
    // -q first disables local curlrc. No redirects, credentials, or shell.
    let output = Command::new("curl")
        .args(["-q", "-sS", "--proto", "=https", "--connect-timeout", "5",
            "--max-time", "15", "--max-filesize", "1048576", "-H",
            "Accept: application/vnd.github+json", "-H", "User-Agent: cocos-dashboard",
            "--write-out", "\n%{http_code}", LATEST])
        .output().map_err(|e| format!("Update check requires curl: {e}"))?;
    if !output.status.success() { return Err(format!("Update check failed ({})", output.status)); }
    let text = String::from_utf8(output.stdout).map_err(|e| e.to_string())?;
    parse_response(&text)
}

fn parse_response(text: &str) -> Result<Option<DashboardRelease>, String> {
    let (body, code) = text.rsplit_once('\n').ok_or("Missing GitHub HTTP status")?;
    match code.trim() {
        "404" => Ok(None), // public repo has no published stable release
        "200" => serde_json::from_str(body).map(Some).map_err(|e| format!("Dashboard release: {e}")),
        code => Err(format!("GitHub update check HTTP {code}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn no_release_and_network_errors_differ() {
        assert!(parse_response("{}\n404").unwrap().is_none());
        assert!(parse_response("{}\n403").is_err());
        assert!(parse_response("{}\n500").is_err());
        assert!(parse_response("invalid\n200").is_err());
        let r = parse_response("{\"tag_name\":\"v1.2.3\",\"draft\":false,\"prerelease\":false,\"body\":\"Changes\"}\n200").unwrap().unwrap();
        assert_eq!(r.tag_name, "v1.2.3");
    }
}
