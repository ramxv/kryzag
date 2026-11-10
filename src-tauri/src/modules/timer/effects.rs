//! Turns domain [`TimerEffect`]s into user-facing alerts. The domain decides
//! *when* something happens; alert implementations (notification, sound) decide
//! *how*, and log their own failures so the timer keeps running.

use super::domain::TimerEffect;

/// Something to do when a focus interval completes.
pub trait FocusAlert: Send + Sync {
    fn on_focus_completed(&self, session_name: &str);
}

/// Fires every alert once for each `FocusCompleted` effect.
pub fn dispatch(effects: &[TimerEffect], session_name: &str, alerts: &[Box<dyn FocusAlert>]) {
    for effect in effects {
        match effect {
            TimerEffect::FocusCompleted => {
                for alert in alerts {
                    alert.on_focus_completed(session_name);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::{Arc, Mutex};
    use std::time::Duration;

    use super::*;
    use crate::modules::timer::domain::TRANSITION_COUNTDOWN;
    use crate::modules::timer::service::testing::FakeClock;
    use crate::modules::timer::service::{TimerService, TimerUpdate};

    const FOCUS: Duration = Duration::from_secs(20);
    const BREAK: Duration = Duration::from_secs(10);

    /// Records the session names it was called with.
    struct Recorder(Arc<Mutex<Vec<String>>>);

    impl FocusAlert for Recorder {
        fn on_focus_completed(&self, session_name: &str) {
            self.0.lock().unwrap().push(session_name.to_owned());
        }
    }

    struct Harness {
        service: TimerService<FakeClock>,
        clock: FakeClock,
        alerts: Vec<Box<dyn FocusAlert>>,
        notifications: Arc<Mutex<Vec<String>>>,
        sounds: Arc<Mutex<Vec<String>>>,
    }

    impl Harness {
        fn started() -> Self {
            let clock = FakeClock::new();
            let mut service = TimerService::new(clock.clone());
            service.start("Math Study", 20, 10).unwrap();
            let notifications = Arc::new(Mutex::new(Vec::new()));
            let sounds = Arc::new(Mutex::new(Vec::new()));
            let alerts: Vec<Box<dyn FocusAlert>> = vec![
                Box::new(Recorder(notifications.clone())),
                Box::new(Recorder(sounds.clone())),
            ];
            Self {
                service,
                clock,
                alerts,
                notifications,
                sounds,
            }
        }

        /// Mirrors the runtime: runs a service call, then dispatches whatever
        /// effects its update carries.
        fn run(&mut self, call: impl FnOnce(&mut TimerService<FakeClock>) -> Option<TimerUpdate>) {
            let update = call(&mut self.service);
            self.deliver(update);
        }

        fn deliver(&self, update: Option<TimerUpdate>) {
            if let Some(update) = update {
                let name = update
                    .snapshot
                    .config
                    .as_ref()
                    .map_or("", |config| config.name.as_str());
                dispatch(&update.effects, name, &self.alerts);
            }
        }

        fn counts(&self) -> (usize, usize) {
            (
                self.notifications.lock().unwrap().len(),
                self.sounds.lock().unwrap().len(),
            )
        }
    }

    #[test]
    fn focus_completion_notifies_once() {
        let mut h = Harness::started();
        h.run(|s| s.tick());
        assert_eq!(h.counts(), (0, 0));

        h.clock.advance(FOCUS);
        h.run(|s| s.tick());
        h.clock.advance(Duration::from_secs(1));
        h.run(|s| s.tick());
        h.run(|s| Some(s.state()));

        assert_eq!(h.counts(), (1, 1));
        assert_eq!(*h.notifications.lock().unwrap(), vec!["Math Study"]);
    }

    #[test]
    fn break_completion_does_not_notify() {
        let mut h = Harness::started();
        h.clock.advance(FOCUS);
        h.run(|s| s.tick());
        assert_eq!(h.counts(), (1, 1));

        h.clock.advance(TRANSITION_COUNTDOWN);
        h.run(|s| s.tick());
        h.clock.advance(BREAK);
        h.run(|s| s.tick());
        h.run(|s| s.end_session().ok());

        assert_eq!(h.counts(), (1, 1));
    }

    #[test]
    fn late_advance_notifies_once() {
        let mut h = Harness::started();

        // One catch-up long after focus, the countdown and the break all ended.
        h.clock
            .advance(FOCUS + TRANSITION_COUNTDOWN + BREAK + Duration::from_secs(600));
        h.run(|s| s.tick());
        h.run(|s| s.tick());

        assert_eq!(h.counts(), (1, 1));
    }

    #[test]
    fn each_cycle_notifies_once() {
        let mut h = Harness::started();
        h.clock.advance(FOCUS + TRANSITION_COUNTDOWN + BREAK);
        h.run(|s| s.tick());
        h.run(|s| s.continue_session().ok());

        h.clock.advance(FOCUS);
        h.run(|s| s.tick());

        assert_eq!(h.counts(), (2, 2));
    }

    #[test]
    fn command_catch_up_notifies_once() {
        let mut h = Harness::started();
        h.run(|s| s.tick());
        h.clock.advance(FOCUS);

        // The pause's catch-up produces the effect; the next tick must not repeat it.
        h.run(|s| s.pause().ok());
        h.run(|s| s.tick());

        assert_eq!(h.counts(), (1, 1));
    }

    #[test]
    fn dispatch_without_effects_does_nothing() {
        let h = Harness::started();

        dispatch(&[], "Math Study", &h.alerts);

        assert_eq!(h.counts(), (0, 0));
    }
}
