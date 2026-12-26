//! Platform-independent core of ocrd.
//!
//! Everything here is sans-IO: state machines consume events and return effects, and the
//! platform layer performs them. Nothing in this crate touches windows, sockets or files,
//! which is what lets macOS and Linux front ends reuse it unchanged.
#![forbid(unsafe_code)]

/// What the program is called wherever people read it.
pub const NAME: &str = "ocrd";

pub mod api;
pub mod check;
pub mod config;
pub mod expr;
pub mod hotkey;
pub mod i18n;
pub mod lang;
pub mod layout;
pub mod plugin;
pub mod png;
pub mod ports;
pub mod protocol;
pub mod provider;
pub mod registry;
pub mod session;
pub mod text;
pub mod update;
