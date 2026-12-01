//! The SQLite backend of the project store (native only: bundled SQLite does not
//! build for the browser).

mod sqlite;

pub use sqlite::{SqliteStore, SCHEMA};
