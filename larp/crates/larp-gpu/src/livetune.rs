//! Switches of the reprises from other forks of larp and from pull requests
//! of larp that can change while the title runs: each has its variable, read at
//! start, and its key in the `LARP_AMBIENT_LIVE` file (`crate::ambient`),
//! read again whenever the file changes. To compare with and without in
//! one session, without a restart.

use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, Ordering};

/// One `key=value` line of the live file that the stand-in did not take.
pub(crate) fn set_live(key: &str, value: &str) {
    match key {
        "tilesbarrier" => {
            let on = value != "0";
            tiles_barrier_cell().store(on, Ordering::Relaxed);
            tracing::info!(on, "global UAV barriers around tiled_lighting:CS_MaterialTilesInitial: updated live");
        }
        _ => {}
    }
}

fn tiles_barrier_cell() -> &'static AtomicBool {
    static ON: OnceLock<AtomicBool> = OnceLock::new();
    ON.get_or_init(|| AtomicBool::new(larp_core::switch::on("LARP_TILES_BARRIER")))
}

/// Whether the dispatches of `tiled_lighting:CS_MaterialTilesInitial` get a
/// global UAV barrier before and after (`crate::pipeline::host::TILES_INITIAL`,
/// larpcity/larp PR #4576): off unless `LARP_TILES_BARRIER=1`, or
/// `tilesbarrier=1` live.
pub(crate) fn tiles_barrier_on() -> bool {
    tiles_barrier_cell().load(Ordering::Relaxed)
}
