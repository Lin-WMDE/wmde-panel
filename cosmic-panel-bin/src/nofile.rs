// SPDX-License-Identifier: MPL-2.0

//! The descriptor limit of the panel.
//!
//! The panel holds descriptors for every applet it embeds: the Wayland socket,
//! the pipes of its output, its pidfd and the shared memory of its buffers.
//! Several panels full of applets come close to the default soft limit of 1024,
//! and rebuilding a panel holds the old applets and the new ones at once for a
//! moment. The soft limit is raised to the hard one at start, as compositors
//! do. Applets get the original limit back, so that the programs they launch
//! start with the limit they expect.

use std::sync::OnceLock;

use smithay::reexports::rustix::io::Errno;
use smithay::reexports::rustix::process::{Pid, Resource, Rlimit, getrlimit, prlimit, setrlimit};
use tracing::{info, warn};

/// The limit the panel was started with, kept when it was raised.
static ORIGINAL: OnceLock<Rlimit> = OnceLock::new();

/// Raises the soft descriptor limit to the hard one.
pub fn raise() {
    let original = getrlimit(Resource::Nofile);
    if original.current == original.maximum {
        return;
    }
    let raised = Rlimit { current: original.maximum, maximum: original.maximum };
    match setrlimit(Resource::Nofile, raised) {
        Ok(()) => {
            info!(?original, ?raised, "Raised the descriptor limit");
            _ = ORIGINAL.set(original);
        },
        Err(err) => warn!(?original, "Failed to raise the descriptor limit: {err}"),
    }
}

/// Gives the original limit back to the child `pid`.
pub fn restore_for(pid: u32) {
    let Some(original) = ORIGINAL.get() else {
        return;
    };
    let Some(pid) = i32::try_from(pid).ok().and_then(Pid::from_raw) else {
        return;
    };
    match prlimit(Some(pid), Resource::Nofile, *original) {
        // An applet that has already exited needs no limit.
        Ok(_) | Err(Errno::SRCH) => {},
        Err(err) => warn!(?pid, "Failed to restore the descriptor limit of an applet: {err}"),
    }
}
