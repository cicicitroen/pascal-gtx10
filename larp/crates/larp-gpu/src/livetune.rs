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
        "mipsonce" => {
            let on = value != "0";
            mips_trim_once_cell().store(on, Ordering::Relaxed);
            tracing::info!(on, "mips store checked once a title frame instead of once a submission: updated live");
        }
        "scratchreuse" => {
            let on = value != "0";
            scratch_reuse_cell().store(on, Ordering::Relaxed);
            tracing::info!(on, "a draw's table views and kinds in buffers kept from one draw to the next: updated live");
        }
        "onelockbind" => {
            let on = value != "0";
            one_lock_bind_cell().store(on, Ordering::Relaxed);
            tracing::info!(on, "a bound pipeline and its root signature kept under one lock: updated live");
        }
        "tilesbarrier" => {
            let on = value != "0";
            tiles_barrier_cell().store(on, Ordering::Relaxed);
            tracing::info!(on, "global UAV barriers around tiled_lighting:CS_MaterialTilesInitial: updated live");
        }
        _ => {}
    }
}

/// A reprise's switch that is off unless its variable is an on word
/// (`larp_core::switch::on`), read at its first use, which the log says
/// with `what`.
fn off_by_default(cell: &'static OnceLock<AtomicBool>, var: &str, what: &str) -> &'static AtomicBool {
    cell.get_or_init(|| {
        let on = larp_core::switch::on(var);
        tracing::info!(on, "{what} ({var}; off by default)");
        AtomicBool::new(on)
    })
}

fn mips_trim_once_cell() -> &'static AtomicBool {
    static ON: OnceLock<AtomicBool> = OnceLock::new();
    off_by_default(&ON, "LARP_MIPS_TRIM_ONCE", "mips store checked once a title frame instead of once a submission")
}

/// Whether the mips store looks at the card's memory only at the first
/// submission of a title frame (`crate::mips::submission`, larpcity/larp
/// PR #3035): off unless `LARP_MIPS_TRIM_ONCE=1`, or `mipsonce=1` live.
pub(crate) fn mips_trim_once() -> bool {
    mips_trim_once_cell().load(Ordering::Relaxed)
}

fn scratch_reuse_cell() -> &'static AtomicBool {
    static ON: OnceLock<AtomicBool> = OnceLock::new();
    off_by_default(&ON, "LARP_SCRATCH_REUSE", "a draw's table views and kinds in buffers kept from one draw to the next")
}

/// Whether `crate::draw`'s `stage_lists` keeps the buffers of a table's
/// views and their kinds from one table and one draw to the next
/// (larpcity/larp PR #2606) instead of making them anew: off unless
/// `LARP_SCRATCH_REUSE=1`, or `scratchreuse=1` live.
pub(crate) fn scratch_reuse() -> bool {
    scratch_reuse_cell().load(Ordering::Relaxed)
}

fn one_lock_bind_cell() -> &'static AtomicBool {
    static ON: OnceLock<AtomicBool> = OnceLock::new();
    off_by_default(&ON, "LARP_ONE_LOCK_BIND", "a bound pipeline and its root signature kept under one lock")
}

/// Whether `crate::draw`'s bind keeps a pipeline and its root signature
/// under one lock of the list, naming the pipeline for the reports only at
/// its first bind (`crate::host::HostList::keep_pipeline`, larpcity/larp
/// PR #2416), instead of three locks at every change of pipeline: off
/// unless `LARP_ONE_LOCK_BIND=1`, or `onelockbind=1` live.
pub(crate) fn one_lock_bind() -> bool {
    one_lock_bind_cell().load(Ordering::Relaxed)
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
