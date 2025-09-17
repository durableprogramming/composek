pub mod cli;
pub mod commands;
pub mod compose;
pub mod error;
pub mod output;
pub mod path;
pub mod template;
pub mod validation;

pub use error::{ComposekError, Result};

pub const STATUS_OK: i32 = 0;
pub const STATUS_GENERAL_ERROR: i32 = 1;
pub const STATUS_FILE_NOT_FOUND: i32 = 2;
pub const STATUS_PATH_NOT_FOUND: i32 = 3;
pub const STATUS_INVALID_VALUE_TYPE: i32 = 4;
pub const STATUS_VALIDATION_ERROR: i32 = 5;
