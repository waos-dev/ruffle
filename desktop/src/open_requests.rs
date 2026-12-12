//! WaOS port: runtime file/link open-request listener.
//!
//! WaOS4 does not expose a lifecycle `open-requests` stream yet; movies are opened via
//! command-line arguments or the in-app Open File dialog.

use crate::custom_event::RuffleEventSender;
use crate::preferences::GlobalPreferences;

pub async fn open_each(_event_loop: RuffleEventSender, _preferences: GlobalPreferences) {}
