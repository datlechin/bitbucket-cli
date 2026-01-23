use anyhow::{Context as AnyhowContext, Result};
use clap::Subcommand;
use dialoguer::{Input, Password, Select};

use crate::config::Credentials;

use super::Context;

#[derive(Subcommand, Debug)]
pub enum AuthCommands {
    /// Login to Bitbucket
    Login {
        /// Use API token authentication (recommended)
        #[arg(long)]
        with_api_token: bool,

        /// Use OAuth2 token directly
        #[arg(long)]
        with_token: bool,

        /// Login with a web browser (OAuth2 device flow)
        #[arg(long)]
        with_web: bool,

        /// Use legacy app password (deprecated, will be disabled June 2026)
        #[arg(long, hide = true)]
        with_app_password: bool,

        /// Username (for legacy app password auth)
        #[arg(short, long, hide = true)]
        username: Option<String>,
    },

    /// Logout and remove stored credentials
    Logout,

    /// Show authentication status
    Status,

    /// Refresh OAuth2 token
    Refresh,

    /// Setup authentication interactively
    Setup,
}

pub async fn execute(cmd: AuthCommands, ctx: Context) -> Result<()> {
    match cmd {
        AuthCommands::Login {
            with_api_token,
            with_token,
            with_web,
            with_app_password,
            username,
        } => login(ctx, with_api_token, with_token, with_web, with_app_password, username).await,
        AuthCommands::Logout => logout(ctx).await,
        AuthCommands::Status => status(ctx).await,
        AuthCommands::Refresh => refresh(ctx).await,
        AuthCommands::Setup => setup(ctx).await,
    }
}

#[allow(deprecated)]
async fn login(
    ctx: Context,
    with_api_token: bool,
    with_token: bool,
    with_web: bool,
    with_app_password: bool,
    username: Option<String>,
) -> Result<()> {
    if with_web {
        // OAuth2 Device Flow - login with web browser
        return login_with_browser(ctx).await;
    } else if with_api_token {
        // API Token authentication (recommended)
        // Requires Atlassian account email + API token
        let email: String = Input::new()
            .with_prompt("Atlassian account email")
            .interact_text()?;

        let token: String = Password::new()
            .with_prompt("API token")
            .interact()?;

        let creds = Credentials::from_api_token(email, token);

        // Verify credentials work
        ctx.printer.info("Verifying credentials...");
        let test_client = crate::api::BitbucketClient::new(&ctx.config.api_url, creds.clone())?;
        match test_client.get_current_user().await {
            Ok(user) => {
                creds.save_to_keyring()?;
                ctx.printer.success(&format!(
                    "Logged in as {}",
                    user.display_name
                        .unwrap_or_else(|| user.username.unwrap_or_default())
                ));
            }
            Err(e) => {
                anyhow::bail!("Authentication failed: {}", e);
            }
        }
    } else if with_token {
        // Direct OAuth2 token input
        let token: String = Password::new()
            .with_prompt("Enter your Bitbucket OAuth2 access token")
            .interact()?;

        let creds = Credentials::from_oauth2(token, None);
        creds.save_to_keyring()?;
        ctx.printer
            .success("Logged in successfully with OAuth2 access token");
    } else if with_app_password {
        // Legacy App password authentication (deprecated)
        ctx.printer
            .warning("App passwords are deprecated and will be disabled June 9, 2026.");
        ctx.printer.warning("Please migrate to API tokens: https://id.atlassian.com/manage-profile/security/api-tokens");

        let username = match username {
            Some(u) => u,
            None => Input::new()
                .with_prompt("Bitbucket username")
                .interact_text()?,
        };

        let app_password: String = Password::new()
            .with_prompt("Bitbucket app password")
            .interact()?;

        let creds = Credentials::from_app_password(username.clone(), app_password);

        // Verify credentials work
        ctx.printer.info("Verifying credentials...");
        let test_client = crate::api::BitbucketClient::new(&ctx.config.api_url, creds.clone())?;
        match test_client.get_current_user().await {
            Ok(user) => {
                creds.save_to_keyring()?;
                ctx.printer.success(&format!(
                    "Logged in as {} ({})",
                    user.display_name.unwrap_or_default(),
                    username
                ));
            }
            Err(e) => {
                anyhow::bail!("Authentication failed: {}", e);
            }
        }
    } else {
        // Default: interactive selection
        let options = vec![
            "Login with a web browser",
            "API Token (recommended)",
            "OAuth2 Access Token",
            "Repository Access Token",
            "Workspace Access Token",
        ];

        let selection = Select::new()
            .with_prompt("Select authentication method")
            .items(&options)
            .default(0)
            .interact()?;

        match selection {
            0 => {
                // Login with web browser (OAuth2 device flow)
                return login_with_browser(ctx).await;
            }
            1 => {
                // API Token (recommended)
                println!("\nTo create an API token:");
                println!("1. Go to https://id.atlassian.com/manage-profile/security/api-tokens");
                println!("2. Click 'Create API token'");
                println!("3. Give it a label (e.g., 'CLI')");
                println!("4. Select the required scopes (permissions):");
                println!("   - account: Read your account information");
                println!("   - workspace: Access workspaces");
                println!("   - repository: Read/Write repositories");
                println!("   - pullrequest: Read/Write pull requests");
                println!("   - issue: Read/Write issues");
                println!("   - pipeline: Read/Write pipelines");
                println!("   - webhook: Read/Write webhooks");
                println!("5. Optionally scope to a specific workspace");
                println!("6. Click 'Create' and copy the generated token\n");

                let email: String = Input::new()
                    .with_prompt("Atlassian account email")
                    .interact_text()?;

                let token: String = Password::new().with_prompt("API token").interact()?;

                let creds = Credentials::from_api_token(email, token);

                // Verify credentials work
                ctx.printer.info("Verifying credentials...");
                let test_client =
                    crate::api::BitbucketClient::new(&ctx.config.api_url, creds.clone())?;
                match test_client.get_current_user().await {
                    Ok(user) => {
                        creds.save_to_keyring()?;
                        ctx.printer.success(&format!(
                            "Logged in as {}",
                            user.display_name
                                .unwrap_or_else(|| user.username.unwrap_or_default())
                        ));
                    }
                    Err(e) => {
                        anyhow::bail!("Authentication failed: {}", e);
                    }
                }
            }
            2 => {
                // Access Token (OAuth2)
                let token: String = Password::new()
                    .with_prompt("Enter your OAuth2 access token")
                    .interact()?;

                let creds = Credentials::from_oauth2(token, None);
                creds.save_to_keyring()?;
                ctx.printer
                    .success("Logged in successfully with OAuth2 access token");
            }
            3 => {
                // Repository Access Token
                let token: String = Password::new()
                    .with_prompt("Enter your repository access token")
                    .interact()?;

                let creds = Credentials::from_repository_token(token);
                creds.save_to_keyring()?;
                ctx.printer
                    .success("Logged in successfully with repository token");
            }
            4 => {
                // Workspace Access Token
                let token: String = Password::new()
                    .with_prompt("Enter your workspace access token")
                    .interact()?;

                let creds = Credentials::from_workspace_token(token);
                creds.save_to_keyring()?;
                ctx.printer
                    .success("Logged in successfully with workspace token");
            }
            _ => unreachable!(),
        }
    }

    Ok(())
}

/// Login using OAuth2 authorization code flow with web browser
async fn login_with_browser(ctx: Context) -> Result<()> {
    // Check if OAuth credentials are properly configured
    if !ctx.config.has_oauth_credentials() {
        anyhow::bail!(
            "{}OAuth credentials not configured.{}\n\n\
            The Bitbucket CLI requires OAuth credentials for browser-based authentication.\n\
            The built-in default credentials appear to be incomplete.\n\n\
            {}Please choose one of these options:{}\n\
            \n\
            {}1. Use your own OAuth consumer (Recommended for this build):{}\n\
               a. Go to Bitbucket workspace settings > OAuth consumers\n\
               b. Click 'Add consumer'\n\
               c. Configure:\n\
                  • Name: Bitbucket CLI\n\
                  • Callback URL: http://localhost:8080/callback (exact)\n\
                  • Permissions: Check 'This is a private consumer'\n\
                  • Scopes: account, repository, pullrequest, issue, pipeline, webhook\n\
               d. Save and copy the Key and Secret\n\
               e. Set credentials:\n\
                  bb config set oauth_client_id <your-key>\n\
                  bb config set oauth_client_secret <your-secret>\n\
            \n\
            {}2. Use API token authentication (Simpler alternative):{}\n\
               bb auth login --with-api-token\n\
            \n\
            {}Note for maintainers:{} Update default credentials in src/config/settings.rs\n\
            ",
            "\x1b[1;31m", "\x1b[0m",  // Bold red
            "\x1b[1m", "\x1b[0m",      // Bold
            "\x1b[1;32m", "\x1b[0m",   // Bold green
            "\x1b[1;33m", "\x1b[0m",   // Bold yellow
            "\x1b[2m", "\x1b[0m"       // Dim
        );
    }

    // Get OAuth credentials (with fallback to defaults)
    let client_id = ctx.config.get_oauth_client_id();
    let client_secret = ctx.config.get_oauth_client_secret();

    ctx.printer.info("Logging in with web browser...\n");

    // Create authorization code flow handler
    let oauth_flow = crate::api::AuthorizationCodeFlow::new(client_id, client_secret);

    // Define scopes - request comprehensive access
    let scopes = "account repository pullrequest issue pipeline webhook";

    // Authenticate using authorization code flow
    let token_response = oauth_flow
        .authenticate_with_browser(Some(scopes), 8080)
        .await?;

    // Save credentials
    let creds = Credentials::from_oauth2(
        token_response.access_token,
        token_response.refresh_token,
    );
    creds.save_to_keyring()?;

    // Verify by getting current user
    let test_client = crate::api::BitbucketClient::new(&ctx.config.api_url, creds)?;
    match test_client.get_current_user().await {
        Ok(user) => {
            ctx.printer.success(&format!(
                "\n✓ Logged in as {}",
                user.display_name
                    .unwrap_or_else(|| user.username.unwrap_or_default())
            ));
        }
        Err(e) => {
            ctx.printer
                .warning(&format!("Warning: Could not verify user: {}", e));
            ctx.printer
                .success("Authentication successful (credentials saved)");
        }
    }

    Ok(())
}

async fn logout(ctx: Context) -> Result<()> {
    match Credentials::delete_from_keyring() {
        Ok(_) => {
            ctx.printer.success("Logged out successfully");
        }
        Err(_) => {
            ctx.printer.warning("No stored credentials found");
        }
    }
    Ok(())
}

async fn status(ctx: Context) -> Result<()> {
    // Try to get current user
    match ctx.client.get_current_user().await {
        Ok(user) => {
            if ctx.printer.is_json() {
                ctx.printer.print(&serde_json::json!({
                    "logged_in": true,
                    "user": user
                }))?;
            } else {
                println!("Logged in as: {}", user.display_name.unwrap_or_default());
                if let Some(username) = user.username {
                    println!("Username: {}", username);
                }
                if let Some(uuid) = user.uuid {
                    println!("UUID: {}", uuid);
                }
            }
        }
        Err(e) => {
            if ctx.printer.is_json() {
                ctx.printer.print(&serde_json::json!({
                    "logged_in": false,
                    "error": e.to_string()
                }))?;
            } else {
                ctx.printer.error(&format!("Not logged in: {}", e));
            }
        }
    }
    Ok(())
}

async fn refresh(ctx: Context) -> Result<()> {
    // Load current credentials
    let current_creds = Credentials::from_keyring()
        .with_context(|| "No credentials found. Run 'bb auth login' first.")?;

    // Check if we have a refresh token
    if !current_creds.has_refresh_token() {
        anyhow::bail!(
            "Current credentials do not have a refresh token.\n\
            Only OAuth2 credentials obtained via web browser login can be refreshed.\n\
            Please run 'bb auth login --with-web' to re-authenticate."
        );
    }

    // Get the refresh token
    let refresh_token = match current_creds.auth_method() {
        crate::config::AuthMethod::OAuth2 {
            refresh_token: Some(token),
            ..
        } => token,
        _ => anyhow::bail!("No refresh token available"),
    };

    // Check if OAuth credentials are configured
    if !ctx.config.has_oauth_credentials() {
        anyhow::bail!(
            "OAuth credentials not configured. Cannot refresh token.\n\
            Run 'bb auth login --with-web' to re-authenticate."
        );
    }

    // Get OAuth credentials (with fallback to defaults)
    let client_id = ctx.config.get_oauth_client_id();
    let client_secret = ctx.config.get_oauth_client_secret();

    ctx.printer.info("Refreshing OAuth2 token...");

    // Create OAuth flow handler and refresh the token
    let oauth_flow = crate::api::AuthorizationCodeFlow::new(client_id, client_secret);
    let token_response = oauth_flow.refresh_token(&refresh_token).await?;

    // Save new credentials
    let new_creds = Credentials::from_oauth2(
        token_response.access_token,
        token_response.refresh_token,
    );
    new_creds.save_to_keyring()?;

    ctx.printer.success("Token refreshed successfully");

    Ok(())
}

async fn setup(ctx: Context) -> Result<()> {
    println!("Bitbucket CLI Setup");
    println!("==================\n");

    // Step 1: Authentication
    println!("Step 1: Authentication\n");
    println!("You'll need to create an API Token in Bitbucket:");
    println!("1. Go to https://id.atlassian.com/manage-profile/security/api-tokens");
    println!("2. Click 'Create API token'");
    println!("3. Give it a label (e.g., 'CLI')");
    println!("4. Select the scopes (permissions) you need:");
    println!("   - account: Read your account information");
    println!("   - workspace: Access workspaces");
    println!("   - repository: Read/Write repositories");
    println!("   - pullrequest: Read/Write pull requests");
    println!("   - issue: Read/Write issues");
    println!("   - pipeline: Read/Write pipelines");
    println!("   - webhook: Read/Write webhooks");
    println!("5. Optionally scope to a specific workspace");
    println!("6. Click 'Create' and copy the generated token\n");
    println!("Note: API tokens replace App Passwords (deprecated Sept 2025, disabled June 2026)\n");

    let proceed: bool = dialoguer::Confirm::new()
        .with_prompt("Ready to continue?")
        .default(true)
        .interact()?;

    if !proceed {
        return Ok(());
    }

    let email: String = Input::new()
        .with_prompt("Atlassian account email")
        .interact_text()?;

    let api_token: String = Password::new().with_prompt("API token").interact()?;

    // Verify
    ctx.printer.info("Verifying credentials...");
    let creds = Credentials::from_api_token(email, api_token);
    let test_client = crate::api::BitbucketClient::new(&ctx.config.api_url, creds.clone())?;

    let user = match test_client.get_current_user().await {
        Ok(user) => {
            creds.save_to_keyring()?;
            ctx.printer.success(&format!(
                "Authenticated as {}",
                user.display_name
                    .clone()
                    .unwrap_or_else(|| user.username.clone().unwrap_or_default())
            ));
            user
        }
        Err(e) => {
            anyhow::bail!("Authentication failed: {}", e);
        }
    };

    // Step 2: Default workspace
    println!("\nStep 2: Default Workspace\n");

    let workspaces = test_client.list_workspaces(None, Some(100)).await?;
    if !workspaces.values.is_empty() {
        let workspace_names: Vec<String> = workspaces
            .values
            .iter()
            .map(|w| {
                format!(
                    "{} ({})",
                    w.name.clone().unwrap_or_default(),
                    w.slug.clone().unwrap_or_default()
                )
            })
            .collect();

        let selection = Select::new()
            .with_prompt("Select default workspace")
            .items(&workspace_names)
            .default(0)
            .interact()?;

        let mut config = ctx.config.clone();
        config.default_workspace = workspaces.values[selection].slug.clone();
        config.save()?;

        ctx.printer.success(&format!(
            "Default workspace set to: {}",
            config.default_workspace.unwrap_or_default()
        ));
    }

    println!("\nSetup complete! You can now use the CLI.");
    println!("\nExample commands:");
    println!("  bb repo list              # List repositories");
    println!("  bb pr list                # List pull requests");
    println!("  bb pipeline list          # List pipelines");
    println!("  bb --help                 # Show all commands");

    // Suppress unused variable warning
    let _ = user;

    Ok(())
}
