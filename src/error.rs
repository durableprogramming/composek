use std::path::PathBuf;
use thiserror::Error;

pub type Result<T> = std::result::Result<T, ComposekError>;

#[derive(Error, Debug)]
pub enum ComposekError {
    #[error("Cannot open file: {path}")]
    FileNotFound { path: PathBuf },

    #[error("Path not found: {path}")]
    PathNotFound { path: String },

    #[error("Invalid path syntax. Use dots to separate path segments.\nExample: {example}")]
    InvalidPathSyntax { example: String },

    #[error("Invalid value for {field} - expected {expected}, got {actual}\nExample: {example}")]
    InvalidValueType {
        field: String,
        expected: String,
        actual: String,
        example: String,
    },

    #[error("Validation error: {message}")]
    ValidationError { message: String },

    #[error("YAML parsing error: {0}")]
    YamlError(#[from] serde_yaml::Error),

    #[error("JSON parsing error: {0}")]
    JsonError(#[from] serde_json::Error),

    #[error("IO error: {0}")]
    IoError(#[from] std::io::Error),

    #[error("Template error: {0}")]
    TemplateError(Box<handlebars::TemplateError>),

    #[error("Render error: {0}")]
    RenderError(Box<handlebars::RenderError>),

    #[error("Regex error: {0}")]
    RegexError(#[from] regex::Error),

    #[error("Glob error: {0}")]
    GlobError(#[from] glob::GlobError),

    #[error("Pattern error: {0}")]
    PatternError(#[from] glob::PatternError),

    #[error("General error: {message}")]
    General { message: String },
}

impl From<handlebars::TemplateError> for ComposekError {
    fn from(err: handlebars::TemplateError) -> Self {
        ComposekError::TemplateError(Box::new(err))
    }
}

impl From<handlebars::RenderError> for ComposekError {
    fn from(err: handlebars::RenderError) -> Self {
        ComposekError::RenderError(Box::new(err))
    }
}

impl ComposekError {
    pub fn exit_code(&self) -> i32 {
        use crate::{
            STATUS_FILE_NOT_FOUND, STATUS_GENERAL_ERROR, STATUS_INVALID_VALUE_TYPE,
            STATUS_PATH_NOT_FOUND, STATUS_VALIDATION_ERROR,
        };

        match self {
            ComposekError::FileNotFound { .. } => STATUS_FILE_NOT_FOUND,
            ComposekError::PathNotFound { .. } => STATUS_PATH_NOT_FOUND,
            ComposekError::InvalidValueType { .. } => STATUS_INVALID_VALUE_TYPE,
            ComposekError::ValidationError { .. } => STATUS_VALIDATION_ERROR,
            ComposekError::InvalidPathSyntax { .. } => STATUS_INVALID_VALUE_TYPE,
            _ => STATUS_GENERAL_ERROR,
        }
    }
}
