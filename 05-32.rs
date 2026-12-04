use thiserror::Error;

#[derive(Error, Debug)]
pub enum CacheError {
    #[error("Computation failed: {0}")]
    ComputationFailed(String),

    #[error("Failed to evict entry: {0}")]
    EvictionFailed(String),

    #[error("Failed to serialize cache: {source}")]
    SerializationError {
        #[from]
        source: std::io::Error,
    },
}
