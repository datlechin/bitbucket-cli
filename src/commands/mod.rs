pub mod auth;
pub mod repo;
pub mod pr;
pub mod branch;
pub mod commit;
pub mod issue;
pub mod pipeline;
pub mod workspace;
pub mod webhook;
pub mod download;
pub mod source;
pub mod config;
pub mod api;

use anyhow::Result;
use clap::Subcommand;

use crate::api::BitbucketClient;
use crate::output::{OutputFormat, Printer};
use crate::Config;

/// Application context passed to all commands
pub struct Context {
    pub client: BitbucketClient,
    pub config: Config,
    pub printer: Printer,
}

impl Context {
    pub fn new(client: BitbucketClient, config: Config, format: OutputFormat) -> Self {
        let printer = Printer::new(format, config.color);
        Self {
            client,
            config,
            printer,
        }
    }

    /// Resolve workspace from argument or config, or try git remote
    pub fn resolve_workspace(&self, arg: Option<&str>) -> Result<String> {
        if let Some(ws) = arg {
            return Ok(ws.to_string());
        }
        if let Some(ws) = &self.config.default_workspace {
            return Ok(ws.clone());
        }
        if let Ok((ws, _)) = crate::utils::get_repo_from_remote() {
            return Ok(ws);
        }
        anyhow::bail!("Workspace not specified. Use --workspace or set default_workspace in config.")
    }

    /// Resolve repository from argument or config, or try git remote
    pub fn resolve_repo(&self, arg: Option<&str>) -> Result<String> {
        if let Some(repo) = arg {
            return Ok(repo.to_string());
        }
        if let Some(repo) = &self.config.default_repository {
            return Ok(repo.clone());
        }
        if let Ok((_, repo)) = crate::utils::get_repo_from_remote() {
            return Ok(repo);
        }
        anyhow::bail!("Repository not specified. Use --repo or set default_repository in config.")
    }

    /// Resolve both workspace and repo
    pub fn resolve_workspace_repo(
        &self,
        workspace: Option<&str>,
        repo: Option<&str>,
    ) -> Result<(String, String)> {
        // Priority order:
        // 1. Explicit arguments (workspace/repo flags)
        // 2. Config defaults (default_workspace/default_repository)
        // 3. Git remote detection (fallback)
        
        // If both explicitly provided, use them
        if let (Some(ws), Some(r)) = (workspace, repo) {
            return Ok((ws.to_string(), r.to_string()));
        }

        // Try config defaults first
        let config_ws = self.config.default_workspace.as_deref();
        let config_repo = self.config.default_repository.as_deref();
        
        // Determine final workspace
        let final_workspace = workspace
            .or(config_ws)
            .map(String::from);
        
        // Determine final repo
        let final_repo = repo
            .or(config_repo)
            .map(String::from);
        
        // If we have both from config/args, return them
        if let (Some(ws), Some(r)) = (&final_workspace, &final_repo) {
            return Ok((ws.clone(), r.clone()));
        }
        
        // Try to fill in missing values from git remote
        if let Ok((git_ws, git_r)) = crate::utils::get_repo_from_remote() {
            let ws = final_workspace.unwrap_or(git_ws);
            let r = final_repo.unwrap_or(git_r);
            return Ok((ws, r));
        }
        
        // If still missing values, bail with helpful error
        if final_workspace.is_none() {
            anyhow::bail!(
                "Workspace not specified. Use --workspace, set default_workspace in config, or run from a git repo."
            );
        }
        if final_repo.is_none() {
            anyhow::bail!(
                "Repository not specified. Use --repo, set default_repository in config, or run from a git repo."
            );
        }
        
        Ok((final_workspace.unwrap(), final_repo.unwrap()))
    }
}

/// All CLI subcommands
#[derive(Subcommand, Debug)]
pub enum Commands {
    /// Authentication commands
    #[command(subcommand)]
    Auth(auth::AuthCommands),

    /// Repository commands
    #[command(subcommand, alias = "repos")]
    Repo(repo::RepoCommands),

    /// Pull request commands
    #[command(subcommand, alias = "pull-request")]
    Pr(pr::PrCommands),

    /// Branch commands
    #[command(subcommand)]
    Branch(branch::BranchCommands),

    /// Commit commands
    #[command(subcommand)]
    Commit(commit::CommitCommands),

    /// Issue commands
    #[command(subcommand)]
    Issue(issue::IssueCommands),

    /// Pipeline commands
    #[command(subcommand, alias = "pipelines")]
    Pipeline(pipeline::PipelineCommands),

    /// Workspace commands
    #[command(subcommand)]
    Workspace(workspace::WorkspaceCommands),

    /// Project commands
    #[command(subcommand)]
    Project(workspace::ProjectCommands),

    /// Webhook commands
    #[command(subcommand)]
    Webhook(webhook::WebhookCommands),

    /// Download commands
    #[command(subcommand)]
    Download(download::DownloadCommands),

    /// Source/file commands
    #[command(subcommand, alias = "file")]
    Source(source::SourceCommands),

    /// Configuration commands
    #[command(subcommand)]
    Config(config::ConfigCommands),

    /// Raw API access (for AI agents)
    #[command(subcommand)]
    Api(api::ApiCommands),
}

/// Execute a command
pub async fn execute(cmd: Commands, ctx: Context) -> Result<()> {
    match cmd {
        Commands::Auth(cmd) => auth::execute(cmd, ctx).await,
        Commands::Repo(cmd) => repo::execute(cmd, ctx).await,
        Commands::Pr(cmd) => pr::execute(cmd, ctx).await,
        Commands::Branch(cmd) => branch::execute(cmd, ctx).await,
        Commands::Commit(cmd) => commit::execute(cmd, ctx).await,
        Commands::Issue(cmd) => issue::execute(cmd, ctx).await,
        Commands::Pipeline(cmd) => pipeline::execute(cmd, ctx).await,
        Commands::Workspace(cmd) => workspace::execute_workspace(cmd, ctx).await,
        Commands::Project(cmd) => workspace::execute_project(cmd, ctx).await,
        Commands::Webhook(cmd) => webhook::execute(cmd, ctx).await,
        Commands::Download(cmd) => download::execute(cmd, ctx).await,
        Commands::Source(cmd) => source::execute(cmd, ctx).await,
        Commands::Config(cmd) => config::execute(cmd, ctx).await,
        Commands::Api(cmd) => api::execute(cmd, ctx).await,
    }
}
