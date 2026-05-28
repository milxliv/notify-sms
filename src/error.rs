use thiserror::Error;

#[derive(Error, Debug)]
pub enum SmsError {
    #[error("HTTP request failed: {0}")]
    Http(#[from] reqwest::Error),

    #[error("API error ({status}): {detail}")]
    Api { status: u16, detail: String },

    #[error("Authentication failed — check API key")]
    AuthFailed,

    #[error("Rate limited — retry after {retry_after_secs}s")]
    RateLimited { retry_after_secs: u64 },

    #[error("Invalid phone number: {0}")]
    InvalidNumber(String),

    #[error("Configuration error: {0}")]
    Config(String),
}
