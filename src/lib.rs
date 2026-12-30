// Public API for qnote library
pub mod cli;
pub mod commands;
pub mod config;
pub mod db;
pub mod tui;
pub mod utils;

// Re-export commonly used types
pub use config::DatabaseConfig;
pub use db::{Database, Note};
