pub mod bus;
pub mod desktop;
#[cfg(target_os = "linux")]
pub mod interfaces;
#[cfg(target_os = "linux")]
pub mod server;
pub mod types;

pub use types::{MediaEvent, MediaPosition, SeekDir, sanitize_track_id};

#[cfg(target_os = "linux")]
pub use server::MprisControls;
