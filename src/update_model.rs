//! Dashboard release identity and update eligibility; no I/O.
use serde::Deserialize;

pub const CURRENT_VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Clone, Debug, Deserialize)]
pub struct DashboardRelease {
    pub tag_name: String,
    pub draft: bool,
    pub prerelease: bool,
    #[serde(default)]
    pub body: Option<String>,
}

/// Stable SemVer core only. Releases must use vMAJOR.MINOR.PATCH or MAJOR.MINOR.PATCH.
/// Pre-release/build metadata and arbitrary tags are not update candidates.
pub fn stable_version(tag: &str) -> Option<[u64; 3]> {
    let mut parts = tag.strip_prefix('v').unwrap_or(tag).split('.');
    let mut version = [0; 3];
    for n in &mut version {
        let p = parts.next()?;
        if p.is_empty() || !p.bytes().all(|c| c.is_ascii_digit())
            || (p.len() > 1 && p.starts_with('0')) { return None; }
        *n = p.parse().ok()?;
    }
    if parts.next().is_some() { return None; }
    Some(version)
}

impl DashboardRelease {
    pub fn is_newer_than(&self, current: &str) -> bool {
        !self.draft && !self.prerelease
            && matches!((stable_version(&self.tag_name), stable_version(current)), (Some(a), Some(b)) if a > b)
    }

    /// Do not trust a network-supplied URL. Construct it from a validated tag.
    pub fn release_page(&self) -> Option<String> {
        stable_version(&self.tag_name)?;
        Some(format!("https://github.com/PhuNope/cocos-dashboard-rust/releases/tag/{}", self.tag_name))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn release(tag: &str) -> DashboardRelease {
        DashboardRelease { tag_name: tag.into(), draft: false, prerelease: false, body: None }
    }

    #[test]
    fn numeric_not_lexical_and_no_downgrade() {
        assert!(release("v0.10.0").is_newer_than("0.9.9"));
        assert!(!release("v0.9.9").is_newer_than("0.10.0"));
        assert!(!release("v0.1.0").is_newer_than("0.1.0"));
    }

    #[test]
    fn ignores_draft_prerelease_and_untrusted_tags() {
        let mut r = release("v1.0.0");
        r.draft = true;
        assert!(!r.is_newer_than("0.1.0"));
        r.draft = false;
        r.prerelease = true;
        assert!(!r.is_newer_than("0.1.0"));
        for tag in ["v1.0.0-beta", "v01.0.0", "../evil", "v1.0.0?x", "v1.0", "v1.0.0+build"] {
            assert!(!release(tag).is_newer_than("0.1.0"));
            assert!(release(tag).release_page().is_none());
        }
        assert_eq!(release("v1.2.3").release_page().unwrap(),
            "https://github.com/PhuNope/cocos-dashboard-rust/releases/tag/v1.2.3");
    }
}
