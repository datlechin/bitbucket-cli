use anyhow::Result;
use clap::Parser;

use bitbucket_cli::api::BitbucketClient;
use bitbucket_cli::commands::{self, Commands, Context};
use bitbucket_cli::config::{Config, Credentials};
use bitbucket_cli::output::OutputFormat;

/// Bitbucket CLI - A comprehensive command-line interface for Bitbucket Cloud
/// 
/// Designed for developers and AI agents to interact with Bitbucket repositories,
/// pull requests, pipelines, issues, and more.
/// 
/// Authentication:
///   Set BITBUCKET_USERNAME and BITBUCKET_APP_PASSWORD environment variables,
///   or run `bb auth login` to authenticate interactively.
/// 
/// Examples:
///   bb repo list                           List repositories
///   bb pr list --state OPEN                List open pull requests
///   bb pr create --title "Fix bug"         Create a pull request
///   bb pipeline run --branch main          Trigger a pipeline
///   bb api get /user                       Raw API access
#[derive(Parser, Debug)]
#[command(name = "bb")]
#[command(author, version, about, long_about = None)]
#[command(propagate_version = true)]
pub struct Cli {
    /// Output format
    #[arg(short, long, global = true, default_value = "table")]
    pub output: OutputFormat,

    /// Disable colored output
    #[arg(long, global = true)]
    pub no_color: bool,

    /// Increase verbosity
    #[arg(short, long, global = true, action = clap::ArgAction::Count)]
    pub verbose: u8,

    /// Suppress all output except errors
    #[arg(short, long, global = true)]
    pub quiet: bool,

    /// Workspace to use (overrides config and git remote)
    #[arg(short = 'W', long, global = true, env = "BITBUCKET_WORKSPACE")]
    pub workspace: Option<String>,

    /// Repository to use (overrides config and git remote)
    #[arg(short = 'R', long, global = true, env = "BITBUCKET_REPO")]
    pub repo: Option<String>,

    #[command(subcommand)]
    pub command: Commands,
}

#[tokio::main]
async fn main() -> Result<()> {
    // Parse CLI arguments
    let cli = Cli::parse();

    // Load configuration
    let mut config = Config::load().unwrap_or_default();

    // Override workspace and repo from CLI args
    if cli.workspace.is_some() {
        config.default_workspace = cli.workspace.clone();
    }
    if cli.repo.is_some() {
        config.default_repository = cli.repo.clone();
    }

    // Determine output format
    let output_format = if cli.quiet {
        OutputFormat::Quiet
    } else {
        cli.output
    };

    // Handle auth commands without requiring credentials
    if matches!(cli.command, Commands::Auth(_)) {
        // For auth commands, we may or may not have valid credentials
        let creds = Credentials::from_env()
            .or_else(|_| Credentials::from_keyring())
            .unwrap_or_else(|_| {
                // Create dummy credentials for auth login (uses API token placeholder)
                Credentials::from_api_token("placeholder@example.com".to_string(), "placeholder".to_string())
            });

        let client = BitbucketClient::new(&config.api_url, creds)?;
        let ctx = Context::new(client, config, output_format);
        return commands::execute(cli.command, ctx).await;
    }

    // Handle config commands without requiring credentials
    if matches!(cli.command, Commands::Config(_)) {
        let creds = Credentials::from_env()
            .or_else(|_| Credentials::from_keyring())
            .unwrap_or_else(|_| {
                Credentials::from_api_token("placeholder@example.com".to_string(), "placeholder".to_string())
            });

        let client = BitbucketClient::new(&config.api_url, creds)?;
        let ctx = Context::new(client, config, output_format);
        return commands::execute(cli.command, ctx).await;
    }

    // Load credentials for other commands
    let creds = Credentials::from_env().or_else(|_| Credentials::from_keyring())?;

    // Create API client
    let client = BitbucketClient::new(&config.api_url, creds)?;

    // Create context
    let ctx = Context::new(client, config, output_format);

    // Execute command
    commands::execute(cli.command, ctx).await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn verify_cli() {
        use clap::CommandFactory;
        Cli::command().debug_assert();
    }
}
