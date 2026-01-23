//! OAuth 2.0 Authorization Code Grant implementation for Bitbucket
//! 
//! This module implements RFC 6749 Authorization Code Grant for Bitbucket.
//! It allows CLI applications to authenticate users via a browser with a callback.

use anyhow::{Context, Result};
use serde::Deserialize;
use std::collections::HashMap;
use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, Mutex};
use std::time::Duration;

/// Response from token exchange
#[derive(Debug, Deserialize)]
pub struct TokenResponse {
    /// OAuth2 access token
    pub access_token: String,
    /// Token type (always "bearer" for Bitbucket)
    pub token_type: String,
    /// Time in seconds until the access token expires (typically 3600 = 1 hour)
    pub expires_in: u64,
    /// Refresh token for getting new access tokens
    pub refresh_token: Option<String>,
    /// Scopes granted to this token
    pub scopes: Option<String>,
}

/// Error response from token exchange
#[derive(Debug, Deserialize)]
pub struct TokenErrorResponse {
    /// Error code
    pub error: String,
    /// Human-readable error description
    pub error_description: Option<String>,
}

/// OAuth2 Authorization Code Flow handler
pub struct AuthorizationCodeFlow {
    client_id: String,
    client_secret: String,
    http_client: reqwest::Client,
}

impl AuthorizationCodeFlow {
    /// Create a new authorization code flow handler
    pub fn new(client_id: String, client_secret: String) -> Self {
        Self {
            client_id,
            client_secret,
            http_client: reqwest::Client::new(),
        }
    }

    /// Get the authorization URL for the user to visit
    /// 
    /// # Arguments
    /// * `redirect_uri` - The callback URL (must match what's registered in OAuth consumer)
    /// * `state` - Random state parameter for CSRF protection
    /// * `scopes` - Optional space-separated list of OAuth scopes
    /// 
    /// # Returns
    /// URL that the user should visit in their browser
    pub fn get_authorization_url(
        &self,
        redirect_uri: &str,
        state: &str,
        scopes: Option<&str>,
    ) -> String {
        let mut url = format!(
            "https://bitbucket.org/site/oauth2/authorize?client_id={}&response_type=code&redirect_uri={}&state={}",
            urlencoding::encode(&self.client_id),
            urlencoding::encode(redirect_uri),
            urlencoding::encode(state)
        );
        
        if let Some(s) = scopes {
            url.push_str(&format!("&scope={}", urlencoding::encode(s)));
        }
        
        url
    }

    /// Exchange authorization code for access token
    /// 
    /// # Arguments
    /// * `code` - The authorization code received from the callback
    /// * `redirect_uri` - The same redirect URI used in the authorization request
    /// 
    /// # Returns
    /// TokenResponse containing access token and refresh token
    pub async fn exchange_code(&self, code: &str, redirect_uri: &str) -> Result<TokenResponse> {
        let params = [
            ("grant_type", "authorization_code"),
            ("code", code),
            ("redirect_uri", redirect_uri),
        ];

        let response = self
            .http_client
            .post("https://bitbucket.org/site/oauth2/access_token")
            .basic_auth(&self.client_id, Some(&self.client_secret))
            .form(&params)
            .send()
            .await
            .context("Failed to exchange authorization code for token")?;

        if !response.status().is_success() {
            let status = response.status();
            let error: TokenErrorResponse = response
                .json()
                .await
                .unwrap_or(TokenErrorResponse {
                    error: "unknown".to_string(),
                    error_description: None,
                });
            anyhow::bail!(
                "Token exchange failed ({}): {} - {}",
                status,
                error.error,
                error.error_description.unwrap_or_default()
            );
        }

        response
            .json::<TokenResponse>()
            .await
            .context("Failed to parse token response")
    }

    /// Refresh an access token using a refresh token
    /// 
    /// # Arguments
    /// * `refresh_token` - The refresh token from a previous authentication
    /// 
    /// # Returns
    /// New TokenResponse with fresh access token
    pub async fn refresh_token(&self, refresh_token: &str) -> Result<TokenResponse> {
        let params = [
            ("grant_type", "refresh_token"),
            ("refresh_token", refresh_token),
        ];

        let response = self
            .http_client
            .post("https://bitbucket.org/site/oauth2/access_token")
            .basic_auth(&self.client_id, Some(&self.client_secret))
            .form(&params)
            .send()
            .await
            .context("Failed to refresh token")?;

        if !response.status().is_success() {
            let status = response.status();
            let error: TokenErrorResponse = response
                .json()
                .await
                .unwrap_or(TokenErrorResponse {
                    error: "unknown".to_string(),
                    error_description: None,
                });
            anyhow::bail!(
                "Token refresh failed ({}): {} - {}",
                status,
                error.error,
                error.error_description.unwrap_or_default()
            );
        }

        response
            .json::<TokenResponse>()
            .await
            .context("Failed to parse token response")
    }

    /// Complete authorization code flow with local callback server
    /// 
    /// This is a high-level function that:
    /// 1. Starts a local HTTP server to receive the callback
    /// 2. Opens the user's browser to the authorization URL
    /// 3. Waits for the callback with the authorization code
    /// 4. Exchanges the code for an access token
    /// 
    /// # Arguments
    /// * `scopes` - Optional OAuth scopes to request
    /// * `port` - Port for the local callback server (default: 8080)
    /// 
    /// # Returns
    /// TokenResponse containing access token and refresh token
    pub async fn authenticate_with_browser(
        &self,
        scopes: Option<&str>,
        port: u16,
    ) -> Result<TokenResponse> {
        let redirect_uri = format!("http://localhost:{}/callback", port);
        
        // Generate random state for CSRF protection
        let state = uuid::Uuid::new_v4().to_string();
        
        // Get authorization URL
        let auth_url = self.get_authorization_url(&redirect_uri, &state, scopes);
        
        // Start local callback server
        let callback_result = Arc::new(Mutex::new(None));
        let callback_result_clone = callback_result.clone();
        let state_clone = state.clone();
        
        let listener = TcpListener::bind(format!("127.0.0.1:{}", port))
            .context("Failed to start local callback server. Port may already be in use.")?;
        
        println!("Opening browser for authentication...");
        println!("If browser doesn't open, visit: {}", auth_url);
        println!("\nWaiting for authentication...");
        
        // Open browser
        if let Err(e) = open::that(&auth_url) {
            eprintln!("Failed to open browser automatically: {}", e);
            println!("Please manually open: {}", auth_url);
        }
        
        // Set timeout for the listener
        listener.set_nonblocking(false)?;
        
        // Wait for callback (with timeout)
        let timeout = Duration::from_secs(300); // 5 minutes
        let start = std::time::Instant::now();
        
        for stream in listener.incoming() {
            if start.elapsed() > timeout {
                anyhow::bail!("Authentication timed out. Please try again.");
            }
            
            match stream {
                Ok(stream) => {
                    if handle_callback(stream, &state_clone, &callback_result_clone)? {
                        break;
                    }
                }
                Err(e) => {
                    eprintln!("Connection error: {}", e);
                    continue;
                }
            }
        }
        
        // Get the authorization code from callback
        let result = callback_result.lock().unwrap();
        let (code, state_received) = result.as_ref()
            .ok_or_else(|| anyhow::anyhow!("No authorization code received"))?;
        
        // Verify state matches (CSRF protection)
        if state_received != &state {
            anyhow::bail!("State mismatch. Possible CSRF attack. Please try again.");
        }
        
        // Exchange code for token
        println!("\nExchanging authorization code for access token...");
        self.exchange_code(code, &redirect_uri).await
    }
}

/// Handle incoming callback request
fn handle_callback(
    mut stream: TcpStream,
    expected_state: &str,
    result: &Arc<Mutex<Option<(String, String)>>>,
) -> Result<bool> {
    let buf_reader = BufReader::new(&mut stream);
    let request_line = buf_reader
        .lines()
        .next()
        .ok_or_else(|| anyhow::anyhow!("Empty request"))??;
    
    // Parse the request line: "GET /callback?code=xxx&state=yyy HTTP/1.1"
    let parts: Vec<&str> = request_line.split_whitespace().collect();
    if parts.len() < 2 {
        return Ok(false);
    }
    
    let path = parts[1];
    
    // Check if this is our callback URL
    if !path.starts_with("/callback") {
        send_response(&mut stream, 404, "Not Found", "Invalid callback URL")?;
        return Ok(false);
    }
    
    // Parse query parameters
    let query_params = parse_query_params(path);
    
    // Check for error
    if let Some(error) = query_params.get("error") {
        let error_desc = query_params
            .get("error_description")
            .map(|s| s.as_str())
            .unwrap_or("Unknown error");
        
        send_response(
            &mut stream,
            400,
            "Authorization Failed",
            &format!("Error: {} - {}", error, error_desc),
        )?;
        
        anyhow::bail!("Authorization failed: {} - {}", error, error_desc);
    }
    
    // Get code and state
    let code = query_params
        .get("code")
        .ok_or_else(|| anyhow::anyhow!("No authorization code in callback"))?;
    let state = query_params
        .get("state")
        .ok_or_else(|| anyhow::anyhow!("No state in callback"))?;
    
    // Verify state
    if state != expected_state {
        send_response(&mut stream, 400, "Invalid State", "CSRF check failed")?;
        anyhow::bail!("State mismatch");
    }
    
    // Store result
    *result.lock().unwrap() = Some((code.clone(), state.clone()));
    
    // Send success response
    send_response(
        &mut stream,
        200,
        "Authentication Successful",
        "You can now close this window and return to the CLI.",
    )?;
    
    Ok(true)
}

/// Parse query parameters from URL path
fn parse_query_params(path: &str) -> HashMap<String, String> {
    let mut params = HashMap::new();
    
    if let Some(query_start) = path.find('?') {
        let query = &path[query_start + 1..];
        for pair in query.split('&') {
            if let Some(eq_pos) = pair.find('=') {
                let key = &pair[..eq_pos];
                let value = &pair[eq_pos + 1..];
                params.insert(
                    urlencoding::decode(key).unwrap_or_default().to_string(),
                    urlencoding::decode(value).unwrap_or_default().to_string(),
                );
            }
        }
    }
    
    params
}

/// Send HTTP response to the browser
fn send_response(
    stream: &mut TcpStream,
    status: u16,
    status_text: &str,
    message: &str,
) -> Result<()> {
    let status_line = format!("HTTP/1.1 {} {}", status, status_text);
    let html = format!(
        r#"<!DOCTYPE html>
<html>
<head>
    <title>{}</title>
    <style>
        body {{
            font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, Oxygen, Ubuntu, Cantarell, sans-serif;
            display: flex;
            justify-content: center;
            align-items: center;
            height: 100vh;
            margin: 0;
            background: linear-gradient(135deg, #667eea 0%, #764ba2 100%);
        }}
        .container {{
            background: white;
            padding: 3rem;
            border-radius: 1rem;
            box-shadow: 0 20px 60px rgba(0,0,0,0.3);
            text-align: center;
            max-width: 500px;
        }}
        h1 {{
            color: #333;
            margin-bottom: 1rem;
        }}
        p {{
            color: #666;
            font-size: 1.1rem;
        }}
        .success {{
            color: #0e9f6e;
        }}
        .error {{
            color: #e02424;
        }}
    </style>
</head>
<body>
    <div class="container">
        <h1 class="{}">{}</h1>
        <p>{}</p>
    </div>
</body>
</html>"#,
        status_text,
        if status == 200 { "success" } else { "error" },
        status_text,
        message
    );
    
    let length = html.len();
    let response = format!(
        "{}\r\nContent-Length: {}\r\nContent-Type: text/html\r\n\r\n{}",
        status_line, length, html
    );
    
    stream.write_all(response.as_bytes())?;
    stream.flush()?;
    
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_query_params() {
        let path = "/callback?code=abc123&state=xyz789";
        let params = parse_query_params(path);
        assert_eq!(params.get("code"), Some(&"abc123".to_string()));
        assert_eq!(params.get("state"), Some(&"xyz789".to_string()));
    }

    #[test]
    fn test_authorization_url() {
        let flow = AuthorizationCodeFlow::new(
            "test_client".to_string(),
            "test_secret".to_string(),
        );
        let url = flow.get_authorization_url(
            "http://localhost:8080/callback",
            "random_state",
            Some("account repository"),
        );
        assert!(url.contains("client_id=test_client"));
        assert!(url.contains("response_type=code"));
        assert!(url.contains("redirect_uri=http"));
        assert!(url.contains("state=random_state"));
        assert!(url.contains("scope=account"));
    }
}
