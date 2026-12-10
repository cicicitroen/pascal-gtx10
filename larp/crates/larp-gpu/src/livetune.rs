//! Switches of the reprises from VODKA (skuza-oss/vodka, GPL-3.0-or-later)
//! that can change while the title runs: each has its variable, read at
//! start, and its key in the `LARP_AMBIENT_LIVE` file (`crate::ambient`),
//! read again whenever the file changes. To compare with and without in
//! one session, without a restart.

use std::sync::atomic::Ordering;

/// Starts the `LARP_AMBIENT_LIVE` reader if it is not running yet (it
/// starts with the first draws otherwise).
pub fn watch() {
    crate::ambient::watch();
}

/// One `key=value` line of the live file that the stand-in did not take.
pub(crate) fn set_live(key: &str, value: &str) {
    match key {
        "fencewait" => {
            let on = value != "0";
            crate::fence::title_wait_cell().store(on, Ordering::Relaxed);
            tracing::info!(on, "title fence wait on the value (WaitOnAddress): updated live");
        }
        _ => {}
    }
}
