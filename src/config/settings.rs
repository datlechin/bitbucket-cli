use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

use crate::output::OutputFormat;

/// CLI configuration settings
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// Default workspace to use when not specified
    #[serde(default)]
    pub default_workspace: Option<String>,

    /// Default repository to use when not specified
    #[serde(default)]
    pub default_repository: Option<String>,

    /// Default output format
    #[serde(default)]
    pub output_format: OutputFormat,

    /// Bitbucket API base URL (for Bitbucket Server support)
    #[serde(default = "default_api_url")]
    pub api_url: String,

    /// Enable colored output
    #[serde(default = "default_true")]
    pub color: bool,

    /// Editor command for editing content
    #[serde(default)]
    pub editor: Option<String>,

    /// Pager command for long output
    #[serde(default)]
    pub pager: Option<String>,

    /// Default number of items per page for list commands
    #[serde(default = "default_page_size")]
    pub page_size: u32,

    /// OAuth2 client ID (for OAuth flow)
    /// Falls back to built-in default if not configured
    #[serde(default)]
    pub oauth_client_id: Option<String>,

    /// OAuth2 client secret (for OAuth flow)
    /// Falls back to built-in default if not configured
    #[serde(default)]
    pub oauth_client_secret: Option<String>,

    /// Aliases for common commands
    #[serde(default)]
    pub aliases: std::collections::HashMap<String, String>,
}

fn default_api_url() -> String {
    "https://api.bitbucket.org/2.0".to_string()
}

fn default_true() -> bool {
    true
}

fn default_page_size() -> u32 {
    25
}

fn default_oauth_client_id() -> String {
    // Default OAuth client ID for Bitbucket CLI
    // This is the official OAuth consumer for the Bitbucket CLI project
    // Users can override this by setting BITBUCKET_CLI_OAUTH_CLIENT_ID env var
    // or by running: bb config set oauth_client_id <your-own-client-id>
    std::env::var("BITBUCKET_CLI_OAUTH_CLIENT_ID")
        .unwrap_or_else(|_| "seEZ6TfvE7gLRmh4Ff".to_string())
}

fn default_oauth_client_secret() -> String {
    // Default OAuth client secret for Bitbucket CLI
    // This is the official OAuth consumer for the Bitbucket CLI project
    // Note: In OAuth 2.0 for native/CLI apps, the client secret cannot be truly kept secret.
    // This is a known limitation (see RFC 8252). The security comes from:
    // - Strict redirect_uri validation (http://localhost:8080/callback only)
    // - Short-lived access tokens (1 hour)
    // - State parameter for CSRF protection
    // - Tokens stored securely in OS keychain
    std::env::var("BITBUCKET_CLI_OAUTH_CLIENT_SECRET")
        .unwrap_or_else(|_| "qy3uHeTg8FfftgfE5YBUhWdJFPCUQfss".to_string())
}

impl Default for Config {
    fn default() -> Self {
        Self {
            default_workspace: None,
            default_repository: None,
            output_format: OutputFormat::default(),
            api_url: default_api_url(),
            color: true,
            editor: None,
            pager: None,
            page_size: default_page_size(),
            oauth_client_id: None,
            oauth_client_secret: None,
            aliases: std::collections::HashMap::new(),
        }
    }
}

impl Config {
    /// Get the configuration file path
    pub fn config_path() -> Result<PathBuf> {
        let config_dir = dirs::config_dir()
            .context("Could not determine config directory")?
            .join("bitbucket-cli");

        fs::create_dir_all(&config_dir).context("Failed to create config directory")?;

        Ok(config_dir.join("config.toml"))
    }

    /// Load configuration from file, or create default if not exists
    pub fn load() -> Result<Self> {
        let path = Self::config_path()?;

        if path.exists() {
            let content = fs::read_to_string(&path).context("Failed to read config file")?;
            let config: Config = toml::from_str(&content).context("Failed to parse config file")?;
            Ok(config)
        } else {
            Ok(Self::default())
        }
    }

    /// Save configuration to file
    pub fn save(&self) -> Result<()> {
        let path = Self::config_path()?;
        let content = toml::to_string_pretty(self).context("Failed to serialize config")?;
        fs::write(&path, content).context("Failed to write config file")?;
        Ok(())
    }

    /// Get workspace, preferring command-line arg over config
    pub fn get_workspace(&self, arg: Option<&str>) -> Option<String> {
        arg.map(|s| s.to_string())
            .or_else(|| self.default_workspace.clone())
    }

    /// Get repository, preferring command-line arg over config
    pub fn get_repository(&self, arg: Option<&str>) -> Option<String> {
        arg.map(|s| s.to_string())
            .or_else(|| self.default_repository.clone())
    }

    /// Try to detect workspace and repo from current git remote
    pub fn from_git_remote() -> Option<(String, String)> {
        let output = std::process::Command::new("git")
            .args(["remote", "get-url", "origin"])
            .output()
            .ok()?;

        if !output.status.success() {
            return None;
        }

        let url = String::from_utf8_lossy(&output.stdout);
        Self::parse_bitbucket_url(&url)
    }

    /// Get OAuth client ID, using default if not configured
    pub fn get_oauth_client_id(&self) -> String {
        self.oauth_client_id
            .clone()
            .or_else(|| std::env::var("BITBUCKET_CLI_OAUTH_CLIENT_ID").ok())
            .unwrap_or_else(default_oauth_client_id)
    }

    /// Get OAuth client secret, using default if not configured
    pub fn get_oauth_client_secret(&self) -> String {
        self.oauth_client_secret
            .clone()
            .or_else(|| std::env::var("BITBUCKET_CLI_OAUTH_CLIENT_SECRET").ok())
            .unwrap_or_else(default_oauth_client_secret)
    }

    /// Check if OAuth credentials are configured (either in config or as defaults)
    pub fn has_oauth_credentials(&self) -> bool {
        let client_id = self.get_oauth_client_id();
        let client_secret = self.get_oauth_client_secret();

        // Check if credentials look valid (not placeholders)
        let valid_client_id = !client_id.is_empty()
            && !client_id.starts_with("YOUR_DEFAULT_")
            && !client_id.starts_with("REPLACE_WITH_");

        let valid_client_secret = !client_secret.is_empty()
            && !client_secret.starts_with("YOUR_DEFAULT_")
            && !client_secret.starts_with("REPLACE_WITH_");

        valid_client_id && valid_client_secret
    }

    /// Parse a Bitbucket URL to extract workspace and repo
    pub fn parse_bitbucket_url(url: &str) -> Option<(String, String)> {
        let url = url.trim();

        // SSH format: git@bitbucket.org:workspace/repo.git
        if let Some(path) = url.strip_prefix("git@bitbucket.org:") {
            let path = path.trim_end_matches(".git");
            let parts: Vec<&str> = path.split('/').collect();
            if parts.len() >= 2 {
                return Some((parts[0].to_string(), parts[1].to_string()));
            }
        }

        // HTTPS format: https://bitbucket.org/workspace/repo.git
        if url.contains("bitbucket.org") {
            if let Ok(parsed) = url::Url::parse(url) {
                let path = parsed
                    .path()
                    .trim_start_matches('/')
                    .trim_end_matches(".git");
                let parts: Vec<&str> = path.split('/').collect();
                if parts.len() >= 2 {
                    return Some((parts[0].to_string(), parts[1].to_string()));
                }
            }
        }

        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_ssh_url() {
        let url = "git@bitbucket.org:myworkspace/myrepo.git";
        let result = Config::parse_bitbucket_url(url);
        assert_eq!(
            result,
            Some(("myworkspace".to_string(), "myrepo".to_string()))
        );
    }

    #[test]
    fn test_parse_https_url() {
        let url = "https://bitbucket.org/myworkspace/myrepo.git";
        let result = Config::parse_bitbucket_url(url);
        assert_eq!(
            result,
            Some(("myworkspace".to_string(), "myrepo".to_string()))
        );
    }
}
