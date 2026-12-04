use thiserror::Error;

#[derive(Error, Debug)]
pub enum ApiError {
    #[error("Network error while connecting to {url}: {source}")]
    NetworkError {
        url: String,
        #[source]
        source: reqwest::Error,
    },

    #[error("Request to {url} timed out after {timeout_secs} seconds")]
    Timeout {
        url: String,
        timeout_secs: u64,
    },

    #[error("HTTP error {status} from {url}: {body}")]
    HttpError {
        url: String,
        status: u16,
        body: String,
    },

    #[error("Failed to parse JSON response from {url}: {source}")]
    JsonParseError {
        url: String,
        #[source]
        source: serde_json::Error,
    },

    #[error("Invalid response from {url}: {reason}")]
    ValidationError {
        url: String,
        reason: String,
    },
}
