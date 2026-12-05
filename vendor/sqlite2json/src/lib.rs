//! sqlite2json: read SQLite database files and export their logical
//! content. Two backends share one model and one output layer:
//!
//! * `engine` -- the SQLite library bundled into the binary (rusqlite with
//!   the `bundled` feature), opened read-only;
//! * `raw` -- an independent parser of the documented file format
//!   (header, B-trees, records, overflow pages, WAL), not linked to SQLite.

pub mod backend;
pub mod detect;
pub mod engine;
pub mod model;
pub mod output;
pub mod profile;
pub mod raw;
pub mod sqlparse;
pub mod text;
