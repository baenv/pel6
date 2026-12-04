//! pixel-draw: a headless pixel art engine for AI agents.
//!
//! A project is an append-only event log (`events.jsonl`) of script commands.
//! The canvas is the result of replaying the log, so undo, time travel and
//! "who did what" all come from the same data.

pub mod aseprite;
pub mod doc;
pub mod lint;
pub mod project;
pub mod render;
pub mod script;
pub mod server;

pub use doc::{Change, Doc};
pub use project::{Event, Project};
