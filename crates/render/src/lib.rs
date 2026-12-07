//! Bevy-specific presentation boundary.
//!
//! The native feature enables a graphics smoke scene, not a player editor or a
//! world renderer. Core model and SDK types must remain independent of Bevy.

#[cfg(feature = "native")]
mod native;

#[cfg(feature = "native")]
pub use native::run;
