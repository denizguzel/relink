//! Installing a found release by itself, without asking: only while the
//! window is closed (the restart would close it under the user) and while
//! nothing is pending (a scheduled fix, the VPN's routes still arriving),
//! so the restart goes unnoticed. The new version starts in the tray.

use super::Monitor;

/// What the quiet install looks at.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Moment {
    /// The setting: keep Re-Link up to date by itself.
    pub enabled: bool,
    /// The release found has a file for this platform.
    pub installable: bool,
    /// A quiet install was already tried for this release in this run.
    pub tried: bool,
    /// The window is on screen (minimized counts).
    pub window_shown: bool,
    /// A fix is scheduled or the VPN's routes are still settling.
    pub busy: bool,
}

/// Whether to install the found release now.
pub(super) fn install_now(m: Moment) -> bool {
    m.enabled && m.installable && !m.tried && !m.window_shown && !m.busy
}

impl Monitor {
    /// Starts a quiet install when the moment allows it; once per release.
    pub(super) fn maybe_update_quietly(&mut self) {
        let Some(found) = &self.updates.found else {
            return;
        };
        let moment = Moment {
            enabled: self.cfg.lock().unwrap().check_updates,
            installable: found.download.is_some(),
            tried: self.updates.tried.as_ref() == Some(&found.version),
            window_shown: self.handle.is_visible(),
            busy: self.engine.next_deadline().is_some()
                || self.last_report.as_ref().is_some_and(|r| r.settling),
        };
        if !install_now(moment) {
            return;
        }
        self.updates.tried = Some(found.version.clone());
        self.install_update(true);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ready() -> Moment {
        Moment {
            enabled: true,
            installable: true,
            ..Moment::default()
        }
    }

    #[test]
    fn installs_when_nobody_watches_and_nothing_is_pending() {
        assert!(install_now(ready()));
    }

    #[test]
    fn waits_while_the_window_shows_or_work_is_pending() {
        let shown = Moment {
            window_shown: true,
            ..ready()
        };
        let busy = Moment {
            busy: true,
            ..ready()
        };
        assert!(!install_now(shown));
        assert!(!install_now(busy));
    }

    #[test]
    fn never_when_switched_off_unavailable_or_already_tried() {
        for m in [
            Moment {
                enabled: false,
                ..ready()
            },
            Moment {
                installable: false,
                ..ready()
            },
            Moment {
                tried: true,
                ..ready()
            },
        ] {
            assert!(!install_now(m), "{m:?}");
        }
    }
}
