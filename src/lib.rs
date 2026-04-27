//! Locasta: location and activity journal (shared library surface for the CLI).
//!
//! The CLI binary in `main.rs` uses [`journal`] for all persistence and models.

pub mod journal;
pub mod update;
