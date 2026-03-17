use thiserror::Error;

#[derive(Debug, Error)]
pub enum Error {
    #[error("HTTP request failed: {0}")]
    Http(#[from] reqwest::Error),

    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),

    #[error("API error: {message}")]
    Api { message: String },

    #[error("Authentication required. Run `zaim auth login` first.")]
    AuthRequired,

    #[error("OAuth error: {0}")]
    OAuth(String),

    #[error("Credential backend error: {0}")]
    Credential(String),

    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
}

pub type Result<T> = std::result::Result<T, Error>;

impl Error {
    pub fn exit_code(&self) -> i32 {
        match self {
            Error::AuthRequired | Error::OAuth(_) => 2,
            _ => 1,
        }
    }

    pub fn code(&self) -> &str {
        match self {
            Error::Http(_) => "HTTP_ERROR",
            Error::Json(_) => "JSON_ERROR",
            Error::Api { .. } => "API_ERROR",
            Error::AuthRequired => "AUTH_REQUIRED",
            Error::OAuth(_) => "OAUTH_ERROR",
            Error::Credential(_) => "CREDENTIAL_ERROR",
            Error::Io(_) => "IO_ERROR",
        }
    }
}
