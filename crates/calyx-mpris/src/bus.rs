//! Whether there is a D-Bus session bus to register on. Over SSH there is
//! usually none, and then calyx publishes no MPRIS player at all.

use std::ffi::OsString;
use std::path::PathBuf;

/// Whether a D-Bus session bus is there to connect to: its address is set,
/// or its socket exists in the runtime dir.
pub fn has_session_bus(address: Option<OsString>, runtime_dir: Option<PathBuf>) -> bool {
    address.is_some_and(|a| !a.is_empty())
        || runtime_dir.is_some_and(|dir| dir.join("bus").exists())
}

#[cfg(test)]
#[path = "../tests/unit/bus.rs"]
mod tests;
