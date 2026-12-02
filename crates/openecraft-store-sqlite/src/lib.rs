//! The SQLite backend of the project store (native only: bundled SQLite does not
//! build for the browser).

mod folder;
mod sqlite;

pub use folder::register;
pub use sqlite::{SqliteStore, SCHEMA};
