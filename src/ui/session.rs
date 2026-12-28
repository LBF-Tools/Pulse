use super::*;

// Each hold has its own release event. In particular, reconnecting does
// not imply an unlock, and waking the machine cannot unminimize a window.
#[derive(Default)]
pub(super) struct Session {
    locked: Option<bool>,
    disconnected: Option<bool>,
    suspended: bool,
}

impl Session {
    pub(super) fn held(&self) -> bool {
        self.locked == Some(true) || self.disconnected == Some(true) || self.suspended
    }

    pub(super) fn initial(&mut self, locked: bool, disconnected: bool) {
        // A notification may have arrived while the worker was querying WTS.
        self.locked.get_or_insert(locked);
        self.disconnected.get_or_insert(disconnected);
    }

    pub(super) fn change(&mut self, event: u32) {
        match event {
            WTS_SESSION_LOCK => self.locked = Some(true),
            WTS_SESSION_UNLOCK => self.locked = Some(false),
            WTS_CONSOLE_DISCONNECT | WTS_REMOTE_DISCONNECT => self.disconnected = Some(true),
            WTS_CONSOLE_CONNECT | WTS_REMOTE_CONNECT => self.disconnected = Some(false),
            _ => {}
        }
    }

    pub(super) fn power(&mut self, event: u32) {
        match event {
            PBT_APMSUSPEND => self.suspended = true,
            PBT_APMRESUMEAUTOMATIC | PBT_APMRESUMESUSPEND | PBT_APMRESUMECRITICAL => {
                self.suspended = false;
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore = "requires an unlocked, connected Windows desktop"]
    fn reads_current_session_flags() {
        assert_eq!(crate::sessions::initial_holds(), Some((false, false)));
    }

    #[test]
    fn late_startup_data_cannot_reverse_notifications() {
        let mut s = Session::default();
        s.change(WTS_SESSION_UNLOCK);
        s.initial(true, true);
        assert!(s.held());
        s.change(WTS_CONSOLE_CONNECT);
        assert!(!s.held());
        let mut s = Session::default();
        s.change(WTS_REMOTE_CONNECT);
        s.initial(true, true);
        assert!(s.held());
        s.change(WTS_SESSION_UNLOCK);
        assert!(!s.held());
        let mut s = Session::default();
        s.change(WTS_SESSION_LOCK);
        s.initial(false, false);
        assert!(s.held());
    }

    #[test]
    fn resume_reconnect_and_unlock_clear_only_their_own_hold() {
        for order in [
            [0, 1, 2],
            [0, 2, 1],
            [1, 0, 2],
            [1, 2, 0],
            [2, 0, 1],
            [2, 1, 0],
        ] {
            let mut s = Session::default();
            s.change(WTS_REMOTE_DISCONNECT);
            s.change(WTS_SESSION_LOCK);
            s.power(PBT_APMSUSPEND);
            for (i, event) in order.into_iter().enumerate() {
                match event {
                    0 => s.change(WTS_SESSION_UNLOCK),
                    1 => s.change(WTS_CONSOLE_CONNECT),
                    _ => {
                        s.power(PBT_APMRESUMEAUTOMATIC);
                        s.power(PBT_APMRESUMESUSPEND);
                    }
                }
                assert_eq!(s.held(), i != 2);
            }
        }
    }
}
