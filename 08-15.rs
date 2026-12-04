use thiserror::Error;
use std::path::PathBuf;

#[derive(Error, Debug)]
pub enum DepsError {
    #[error("Failed to read manifest from {path}: {source}")]
    ManifestRead {
        path: PathBuf,
        source: std::io::Error,
    },

    #[error("Failed to parse manifest from {path}: {source}")]
    ManifestParse {
        path: PathBuf,
        source: toml::de::Error,
    },

    #[error("Workspace configuration error in {path}: {message}")]
    WorkspaceConfig {
        path: PathBuf,
        message: String,
    },

    #[error("Invalid glob pattern '{pattern}': {source}")]
    InvalidGlob {
        pattern: String,
        source: glob::PatternError,
    },

    #[error("Circular dependency detected: {chain}")]
    CircularDependency {
        chain: String,
    },

    #[error("Could not resolve dependency {crate_name} with requirement {requirement}")]
    UnresolvableDependency {
        crate_name: String,
        requirement: String,
    },
}

pub type Result<T> = std::result::Result<T, DepsError>;
