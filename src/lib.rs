//! The generated Listener contract.
#![forbid(unsafe_code)]
#[rustfmt::skip]
#[path = "generated.rs"]
mod generated;
pub use generated::*;

/// The declaration that generated this contract and describes it to clients.
pub const LOGOS: &str = include_str!("../logos/ordinary.logos");
