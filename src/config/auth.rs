use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::env;

/// Authentication method for Bitbucket API
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum AuthMethod {
    /// API Token authentication (replaces App Passwords as of Sept 2025)
    /// Uses Basic auth with Atlassian account email and API token
    /// Can be scoped to specific permissions and optionally to a workspace
    ApiToken {
        /// Atlassian account email address
        email: String,
        /// API token created at https://bitbucket.org/account/settings/api-tokens/
        token: String,
    },
    /// OAuth 2.0 access token
    OAuth2 {
        access_token: String,
        refresh_token: Option<String>,
    },
    /// Repository Access Token (uses Bearer auth)
    RepositoryToken { token: String },
    /// Workspace Access Token (uses Bearer auth)
    WorkspaceToken { token: String },
    /// Legacy App Password (deprecated, will be disabled June 2026)
    #[deprecated(note = "App passwords will be disabled June 9, 2026. Use API tokens instead.")]
    AppPassword {
        username: String,
        app_password: String,
    },
}

/// Credentials manager for Bitbucket authentication
#[derive(Debug, Clone)]
pub struct Credentials {
    auth: AuthMethod,
}

impl Credentials {
    /// Create credentials from API token (recommended method as of Sept 2025)
    /// Requires Atlassian account email and API token
    pub fn from_api_token(email: String, token: String) -> Self {
        Self {
            auth: AuthMethod::ApiToken { email, token },
        }
    }

    /// Create credentials from OAuth2 token
    pub fn from_oauth2(access_token: String, refresh_token: Option<String>) -> Self {
        Self {
            auth: AuthMethod::OAuth2 {
                access_token,
                refresh_token,
            },
        }
    }

    /// Create credentials from repository access token
    pub fn from_repository_token(token: String) -> Self {
        Self {
            auth: AuthMethod::RepositoryToken { token },
        }
    }

    /// Create credentials from workspace access token
    pub fn from_workspace_token(token: String) -> Self {
        Self {
            auth: AuthMethod::WorkspaceToken { token },
        }
    }

    /// Create credentials from app password (deprecated - will be disabled June 2026)
    #[deprecated(
        note = "App passwords will be disabled June 9, 2026. Use from_api_token() instead."
    )]
    #[allow(deprecated)]
    pub fn from_app_password(username: String, app_password: String) -> Self {
        Self {
            auth: AuthMethod::AppPassword {
                username,
                app_password,
            },
        }
    }

    /// Load credentials from environment variables
    #[allow(deprecated)]
    pub fn from_env() -> Result<Self> {
        // Try API Token first (recommended as of Sept 2025)
        // Requires both email and token
        if let (Ok(email), Ok(token)) =
            (env::var("BITBUCKET_EMAIL"), env::var("BITBUCKET_API_TOKEN"))
        {
            return Ok(Self::from_api_token(email, token));
        }

        // Try OAuth2 token
        if let Ok(token) = env::var("BITBUCKET_ACCESS_TOKEN") {
            let refresh = env::var("BITBUCKET_REFRESH_TOKEN").ok();
            return Ok(Self::from_oauth2(token, refresh));
        }

        // Try Repository Token
        if let Ok(token) = env::var("BITBUCKET_REPO_TOKEN") {
            return Ok(Self::from_repository_token(token));
        }

        // Try Workspace Token
        if let Ok(token) = env::var("BITBUCKET_WORKSPACE_TOKEN") {
            return Ok(Self::from_workspace_token(token));
        }

        // Legacy: Try App Password (deprecated, will be disabled June 2026)
        if let (Ok(username), Ok(app_password)) = (
            env::var("BITBUCKET_USERNAME"),
            env::var("BITBUCKET_APP_PASSWORD"),
        ) {
            eprintln!("Warning: App passwords are deprecated and will be disabled June 9, 2026.");
            eprintln!(
                "Please migrate to API tokens: https://id.atlassian.com/manage-profile/security/api-tokens"
            );
            return Ok(Self::from_app_password(username, app_password));
        }

        anyhow::bail!(
            "No authentication credentials found. Set one of:\n\
             - BITBUCKET_EMAIL + BITBUCKET_API_TOKEN (API Token - recommended)\n\
             - BITBUCKET_ACCESS_TOKEN (OAuth2)\n\
             - BITBUCKET_REPO_TOKEN (Repository Access Token)\n\
             - BITBUCKET_WORKSPACE_TOKEN (Workspace Access Token)\n\
             Or run 'bb auth login' to authenticate interactively."
        )
    }

    /// Load credentials from keyring
    pub fn from_keyring() -> Result<Self> {
        let entry =
            keyring::Entry::new("bitbucket-cli", "default").context("Failed to access keyring")?;

        let data = entry
            .get_password()
            .context("No credentials found in keyring. Run 'bb auth login' to authenticate.")?;

        let auth: AuthMethod =
            serde_json::from_str(&data).context("Failed to parse stored credentials")?;

        Ok(Self { auth })
    }

    /// Save credentials to keyring
    pub fn save_to_keyring(&self) -> Result<()> {
        let entry =
            keyring::Entry::new("bitbucket-cli", "default").context("Failed to access keyring")?;

        let data = serde_json::to_string(&self.auth).context("Failed to serialize credentials")?;

        entry
            .set_password(&data)
            .context("Failed to save credentials to keyring")?;

        Ok(())
    }

    /// Delete credentials from keyring
    pub fn delete_from_keyring() -> Result<()> {
        let entry =
            keyring::Entry::new("bitbucket-cli", "default").context("Failed to access keyring")?;

        entry
            .delete_credential()
            .context("Failed to delete credentials from keyring")?;

        Ok(())
    }

    /// Get authorization header value
    #[allow(deprecated)]
    pub fn get_auth_header(&self) -> String {
        match &self.auth {
            AuthMethod::ApiToken { email, token } => {
                // API tokens use Basic auth with email:token
                let credentials = format!("{}:{}", email, token);
                let encoded = base64::Engine::encode(
                    &base64::engine::general_purpose::STANDARD,
                    credentials.as_bytes(),
                );
                format!("Basic {}", encoded)
            }
            AuthMethod::OAuth2 { access_token, .. } => {
                format!("Bearer {}", access_token)
            }
            AuthMethod::RepositoryToken { token } | AuthMethod::WorkspaceToken { token } => {
                format!("Bearer {}", token)
            }
            #[allow(deprecated)]
            AuthMethod::AppPassword {
                username,
                app_password,
            } => {
                // App passwords use Basic auth with username:app_password
                let credentials = format!("{}:{}", username, app_password);
                let encoded = base64::Engine::encode(
                    &base64::engine::general_purpose::STANDARD,
                    credentials.as_bytes(),
                );
                format!("Basic {}", encoded)
            }
        }
    }

    /// Get the authentication method
    pub fn auth_method(&self) -> &AuthMethod {
        &self.auth
    }

    /// Check if this is OAuth2 authentication with a refresh token
    pub fn has_refresh_token(&self) -> bool {
        matches!(
            &self.auth,
            AuthMethod::OAuth2 {
                refresh_token: Some(_),
                ..
            }
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_api_token_auth_header() {
        let creds =
            Credentials::from_api_token("user@example.com".to_string(), "api_token".to_string());
        let header = creds.get_auth_header();
        // API tokens use Basic auth with email:token
        assert!(header.starts_with("Basic "));
        // Verify the base64 encoding is correct
        let expected = base64::Engine::encode(
            &base64::engine::general_purpose::STANDARD,
            b"user@example.com:api_token",
        );
        assert_eq!(header, format!("Basic {}", expected));
    }

    #[test]
    fn test_oauth2_auth_header() {
        let creds = Credentials::from_oauth2("test_token".to_string(), None);
        let header = creds.get_auth_header();
        assert_eq!(header, "Bearer test_token");
    }

    #[test]
    #[allow(deprecated)]
    fn test_legacy_app_password_auth_header() {
        let creds = Credentials::from_app_password("testuser".to_string(), "testpass".to_string());
        let header = creds.get_auth_header();
        assert!(header.starts_with("Basic "));
    }
}
