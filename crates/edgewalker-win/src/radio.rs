//! Notices when the Bluetooth radio is switched off (by the user in Windows).
//! The adapter stays, and Windows goes on calling the
//! advertisement started, but once the radio is on again nothing is
//! advertised any more: the service has to be published again.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use std::time::Duration;

use windows::Devices::Radios::{Radio, RadioKind, RadioState};
use windows::Foundation::TypedEventHandler;

use crate::hogp::wait_for;

/// The radio was off since the last `watch`.
static WENT_OFF: AtomicBool = AtomicBool::new(false);
/// The radio being watched, and the event registration.
static WATCHED: Mutex<Option<(Radio, i64)>> = Mutex::new(None);

pub fn find(limit: Duration) -> Option<Radio> {
    let all = Radio::GetRadiosAsync().and_then(|op| wait_for(op, limit)).ok()?;
    all.into_iter().find(|r| r.Kind() == Ok(RadioKind::Bluetooth))
}

/// Watch the radio there is now (another adapter has another one), and start
/// over with `went_off`. Call before publishing the service: a switch while it
/// is being published then counts.
pub fn watch() {
    let new = find(Duration::from_secs(3)).map(|r| {
        let token = r.StateChanged(&TypedEventHandler::new(|r: windows::core::Ref<Radio>, _| {
            if r.as_ref().is_some_and(|r| r.State() == Ok(RadioState::Off)) {
                note_off();
            }
            Ok(())
        }));
        (r, token.unwrap_or_default())
    });
    let old = std::mem::replace(&mut *WATCHED.lock().unwrap(), new);
    if let Some((r, token)) = old {
        let _ = r.RemoveStateChanged(token);
    }
    WENT_OFF.store(false, Ordering::SeqCst);
}

pub fn is_off() -> bool {
    WATCHED.lock().unwrap().as_ref().is_some_and(|(r, _)| r.State() == Ok(RadioState::Off))
}

pub fn note_off() {
    WENT_OFF.store(true, Ordering::SeqCst);
}

pub fn went_off() -> bool {
    WENT_OFF.load(Ordering::SeqCst)
}
