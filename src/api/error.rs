use thiserror::Error;

/// API error types
#[derive(Error, Debug)]
pub enum ApiError {
    #[error("HTTP error: {0}")]
    Http(#[from] reqwest::Error),

    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),

    #[error("Authentication failed: {0}")]
    AuthenticationFailed(String),

    #[error("Permission denied: {0}")]
    PermissionDenied(String),

    #[error("Resource not found: {0}")]
    NotFound(String),

    #[error("Validation error: {0}")]
    ValidationError(String),

    #[error("Rate limit exceeded")]
    RateLimitExceeded,

    #[error("Server error: {0}")]
    ServerError(String),

    #[error("Conflict: {0}")]
    Conflict(String),

    #[error("Bad request: {0}")]
    BadRequest(String),

    #[error("Bitbucket API error: {message}")]
    BitbucketError {
        status: u16,
        message: String,
        detail: Option<String>,
    },

    #[error("Configuration error: {0}")]
    ConfigError(String),

    #[error("IO error: {0}")]
    IoError(#[from] std::io::Error),

    #[error("{0}")]
    Other(String),
}

impl ApiError {
    /// Create an error from HTTP response
    pub async fn from_response(response: reqwest::Response) -> Self {
        let status = response.status().as_u16();
        let body = response.text().await.unwrap_or_default();

        // Try to parse as Bitbucket error response
        if let Ok(error_resp) = serde_json::from_str::<crate::models::ErrorResponse>(&body) {
            if let Some(error) = error_resp.error {
                return ApiError::BitbucketError {
                    status,
                    message: error.message,
                    detail: error.detail,
                };
            }
        }

        // Fall back to status-based error
        match status {
            400 => ApiError::BadRequest(body),
            401 => ApiError::AuthenticationFailed(body),
            403 => ApiError::PermissionDenied(body),
            404 => ApiError::NotFound(body),
            409 => ApiError::Conflict(body),
            429 => ApiError::RateLimitExceeded,
            500..=599 => ApiError::ServerError(body),
            _ => ApiError::BitbucketError {
                status,
                message: body,
                detail: None,
            },
        }
    }

    /// Check if error is retriable
    pub fn is_retriable(&self) -> bool {
        matches!(
            self,
            ApiError::RateLimitExceeded | ApiError::ServerError(_) | ApiError::Http(_)
        )
    }

    /// Get HTTP status code if available
    pub fn status_code(&self) -> Option<u16> {
        match self {
            ApiError::BitbucketError { status, .. } => Some(*status),
            ApiError::AuthenticationFailed(_) => Some(401),
            ApiError::PermissionDenied(_) => Some(403),
            ApiError::NotFound(_) => Some(404),
            ApiError::RateLimitExceeded => Some(429),
            _ => None,
        }
    }
}

/// API result type alias
pub type ApiResult<T> = Result<T, ApiError>;
