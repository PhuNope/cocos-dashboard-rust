//! Startup update use case. Network work is behind a port; one check per launch.
use std::sync::mpsc::{Receiver, TryRecvError};
use super::{ports::DashboardUpdateSource, update_model::{DashboardRelease, CURRENT_VERSION}};

#[derive(Debug)]
pub enum UpdateState {
    Idle,
    Checking,
    Current,
    Available(DashboardRelease),
    Failed(String),
    Dismissed,
}

pub struct DashboardUpdates {
    pub state: UpdateState,
    pending: Option<Receiver<Result<Option<DashboardRelease>, String>>>,
}

impl Default for DashboardUpdates {
    fn default() -> Self { Self { state: UpdateState::Idle, pending: None } }
}

impl DashboardUpdates {
    pub fn check(&mut self, source: &dyn DashboardUpdateSource) {
        if self.pending.is_some() { return; }
        match source.start_latest_stable() {
            Ok(rx) => { self.pending = Some(rx); self.state = UpdateState::Checking; }
            Err(e) => self.state = UpdateState::Failed(e),
        }
    }

    /// True while checking. A disconnected worker must not leave an endless spinner.
    pub fn poll(&mut self) -> bool {
        let Some(rx) = &self.pending else { return false };
        let result = match rx.try_recv() {
            Ok(result) => result,
            Err(TryRecvError::Empty) => return true,
            Err(TryRecvError::Disconnected) => Err("Update worker disconnected".into()),
        };
        self.pending = None;
        self.state = match result {
            Ok(Some(r)) if r.is_newer_than(CURRENT_VERSION) => UpdateState::Available(r),
            Ok(_) => UpdateState::Current,
            Err(e) => UpdateState::Failed(e),
        };
        false
    }

    pub fn dismiss(&mut self) {
        if matches!(self.state, UpdateState::Available(_)) { self.state = UpdateState::Dismissed; }
    }

    /// Only a confirmed available release can produce a browser handoff.
    pub fn accept(&mut self) -> Option<String> {
        let UpdateState::Available(r) = &self.state else { return None };
        let page = r.release_page()?;
        self.state = UpdateState::Dismissed;
        Some(page)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc;
    struct Fake(Option<DashboardRelease>);
    impl DashboardUpdateSource for Fake {
        fn start_latest_stable(&self) -> Result<Receiver<Result<Option<DashboardRelease>, String>>, String> {
            let (tx, rx) = mpsc::channel();
            tx.send(Ok(self.0.clone())).unwrap();
            Ok(rx)
        }
    }
    #[test]
    fn newer_release_requires_explicit_accept_and_dismiss_is_session_only() {
        let fake = Fake(Some(DashboardRelease{tag_name:"v999.0.0".into(),draft:false,prerelease:false,body:None}));
        let mut service = DashboardUpdates::default();
        assert!(service.accept().is_none());
        service.check(&fake);
        assert!(!service.poll());
        assert!(matches!(service.state, UpdateState::Available(_)));
        service.dismiss();
        assert!(service.accept().is_none());
        service.check(&fake);
        service.poll();
        assert!(service.accept().unwrap().ends_with("/v999.0.0"));
        assert!(service.accept().is_none());
    }
    #[test]
    fn no_release_and_disconnected_worker() {
        let mut service = DashboardUpdates::default();
        service.check(&Fake(None));
        service.poll();
        assert!(matches!(service.state, UpdateState::Current));
        let (tx, rx) = mpsc::channel();
        drop(tx);
        service.pending = Some(rx);
        assert!(!service.poll());
        assert!(matches!(service.state, UpdateState::Failed(_)));
    }
}
