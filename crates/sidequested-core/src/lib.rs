//! Shared types for sidequested: domain models (Todo, Project) and API DTOs.
//!
//! Used by:
//! - `sidequested-server` (storage adapters, API handlers)
//! - `sidequested-desktop` (Tauri embed via re-export)
//! - Web frontend (TS bindings generated from these structs via `specta`/`ts-rs` later)
//!
//! Design: keep this crate dependency-light. No HTTP, no DB, no async runtime.
//! Just types + serialization + validation helpers.

pub mod error;
pub mod ids;
pub mod project;
pub mod todo;

pub use error::{CoreError, CoreResult};
pub use ids::{generate_id, IdKind};
pub use project::{Project, ProjectId, NewProject, UpdateProject};
pub use todo::{Todo, TodoId, TodoStatus, NewTodo, UpdateTodo, Priority};
