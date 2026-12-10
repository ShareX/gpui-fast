#![cfg(any(target_os = "linux", target_os = "freebsd"))]
mod fast;
mod linux;

pub use linux::{current_platform, linux_platform};
#[cfg(any(feature = "wayland", feature = "x11"))]
pub use linux::external_drop; // ShareX patch: #436
#[cfg(any(feature = "wayland", feature = "x11"))]
pub use linux::file_drag; // ShareX patch: #422
#[cfg(any(feature = "wayland", feature = "x11"))]
pub use linux::window_activation; // ShareX patch: #1427
#[cfg(any(feature = "wayland", feature = "x11"))]
pub use linux::window_size; // ShareX patch: #1705
