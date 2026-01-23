use anyhow::Result;
use clap::Subcommand;

use crate::models::{CreateRepository, ForkRepository, ProjectRef};
use crate::output::TableData;
use crate::utils;

use super::Context;

#[derive(Subcommand, Debug)]
pub enum RepoCommands {
    /// List repositories in a workspace
    List {
        /// Workspace slug
        #[arg(short, long)]
        workspace: Option<String>,

        /// Filter query (Bitbucket query syntax)
        #[arg(short = 'Q', long)]
        query: Option<String>,

        /// Sort by field (e.g., "-updated_on" for newest first)
        #[arg(short, long)]
        sort: Option<String>,

        /// Page number
        #[arg(long)]
        page: Option<u32>,

        /// Items per page
        #[arg(long)]
        limit: Option<u32>,
    },

    /// Get repository details
    View {
        /// Repository slug
        #[arg(short, long)]
        repo: Option<String>,

        /// Workspace slug
        #[arg(short, long)]
        workspace: Option<String>,

        /// Show in web browser
        #[arg(long)]
        web: bool,
    },

    /// Create a new repository
    Create {
        /// Repository name
        name: String,

        /// Workspace slug
        #[arg(short, long)]
        workspace: Option<String>,

        /// Project key to add repository to
        #[arg(short, long)]
        project: Option<String>,

        /// Repository description
        #[arg(short, long)]
        description: Option<String>,

        /// Make repository private
        #[arg(long)]
        private: bool,

        /// Make repository public
        #[arg(long)]
        public: bool,

        /// Repository language
        #[arg(short, long)]
        language: Option<String>,

        /// Enable issue tracker
        #[arg(long)]
        has_issues: bool,

        /// Enable wiki
        #[arg(long)]
        has_wiki: bool,
    },

    /// Delete a repository
    Delete {
        /// Repository slug
        #[arg(short, long)]
        repo: Option<String>,

        /// Workspace slug
        #[arg(short, long)]
        workspace: Option<String>,

        /// Skip confirmation
        #[arg(short, long)]
        yes: bool,
    },

    /// Clone a repository
    Clone {
        /// Repository to clone (workspace/repo or just repo if workspace is set)
        repository: String,

        /// Directory to clone into
        #[arg(short, long)]
        directory: Option<String>,

        /// Use SSH instead of HTTPS
        #[arg(long)]
        ssh: bool,
    },

    /// Fork a repository
    Fork {
        /// Repository slug to fork
        #[arg(short, long)]
        repo: Option<String>,

        /// Source workspace
        #[arg(short, long)]
        workspace: Option<String>,

        /// Name for the forked repository
        #[arg(long)]
        name: Option<String>,

        /// Target workspace for the fork
        #[arg(long)]
        target_workspace: Option<String>,

        /// Project key for the fork
        #[arg(long)]
        project: Option<String>,
    },

    /// List repository forks
    Forks {
        /// Repository slug
        #[arg(short, long)]
        repo: Option<String>,

        /// Workspace slug
        #[arg(short, long)]
        workspace: Option<String>,
    },

    /// Show clone URLs
    CloneUrl {
        /// Repository slug
        #[arg(short, long)]
        repo: Option<String>,

        /// Workspace slug
        #[arg(short, long)]
        workspace: Option<String>,
    },

    /// List deploy keys
    DeployKeys {
        /// Repository slug
        #[arg(short, long)]
        repo: Option<String>,

        /// Workspace slug
        #[arg(short, long)]
        workspace: Option<String>,
    },

    /// Add a deploy key
    AddDeployKey {
        /// Repository slug
        #[arg(short, long)]
        repo: Option<String>,

        /// Workspace slug
        #[arg(short, long)]
        workspace: Option<String>,

        /// SSH public key
        #[arg(long)]
        key: String,

        /// Key label
        #[arg(long)]
        label: String,
    },

    /// List default reviewers
    DefaultReviewers {
        /// Repository slug
        #[arg(short, long)]
        repo: Option<String>,

        /// Workspace slug
        #[arg(short, long)]
        workspace: Option<String>,
    },

    /// Sync with upstream (for forks)
    Sync {
        /// Repository slug
        #[arg(short, long)]
        repo: Option<String>,

        /// Workspace slug
        #[arg(short, long)]
        workspace: Option<String>,

        /// Branch to sync
        #[arg(short, long)]
        branch: Option<String>,
    },
}

pub async fn execute(cmd: RepoCommands, ctx: Context) -> Result<()> {
    match cmd {
        RepoCommands::List {
            workspace,
            query,
            sort,
            page,
            limit,
        } => list(ctx, workspace, query, sort, page, limit).await,
        RepoCommands::View {
            repo,
            workspace,
            web,
        } => view(ctx, repo, workspace, web).await,
        RepoCommands::Create {
            name,
            workspace,
            project,
            description,
            private,
            public,
            language,
            has_issues,
            has_wiki,
        } => {
            create(
                ctx, name, workspace, project, description, private, public, language, has_issues,
                has_wiki,
            )
            .await
        }
        RepoCommands::Delete {
            repo,
            workspace,
            yes,
        } => delete(ctx, repo, workspace, yes).await,
        RepoCommands::Clone {
            repository,
            directory,
            ssh,
        } => clone(ctx, repository, directory, ssh).await,
        RepoCommands::Fork {
            repo,
            workspace,
            name,
            target_workspace,
            project,
        } => fork(ctx, repo, workspace, name, target_workspace, project).await,
        RepoCommands::Forks { repo, workspace } => forks(ctx, repo, workspace).await,
        RepoCommands::CloneUrl { repo, workspace } => clone_url(ctx, repo, workspace).await,
        RepoCommands::DeployKeys { repo, workspace } => deploy_keys(ctx, repo, workspace).await,
        RepoCommands::AddDeployKey {
            repo,
            workspace,
            key,
            label,
        } => add_deploy_key(ctx, repo, workspace, key, label).await,
        RepoCommands::DefaultReviewers { repo, workspace } => {
            default_reviewers(ctx, repo, workspace).await
        }
        RepoCommands::Sync {
            repo,
            workspace,
            branch,
        } => sync(ctx, repo, workspace, branch).await,
    }
}

async fn list(
    ctx: Context,
    workspace: Option<String>,
    query: Option<String>,
    sort: Option<String>,
    page: Option<u32>,
    limit: Option<u32>,
) -> Result<()> {
    let ws = ctx.resolve_workspace(workspace.as_deref())?;
    let repos = ctx
        .client
        .list_repositories(&ws, page, limit, query.as_deref(), sort.as_deref())
        .await?;

    if ctx.printer.is_json() {
        ctx.printer.print_list(&repos.values)?;
    } else {
        let mut table = TableData::new(vec![
            "Name",
            "Full Name",
            "Private",
            "Language",
            "Updated",
        ]);

        for repo in &repos.values {
            table.add_row(vec![
                repo.name.clone().unwrap_or_default(),
                repo.full_name.clone().unwrap_or_default(),
                if repo.is_private.unwrap_or(false) {
                    "Yes"
                } else {
                    "No"
                }
                .to_string(),
                repo.language.clone().unwrap_or_else(|| "-".to_string()),
                utils::format_time(repo.updated_on.as_ref()),
            ]);
        }

        ctx.printer.print_table(&table)?;

        if repos.values.is_empty() {
            ctx.printer.info("No repositories found");
        } else if let Some(size) = repos.size {
            ctx.printer
                .info(&format!("Showing {} of {} repositories", repos.values.len(), size));
        }
    }

    Ok(())
}

async fn view(ctx: Context, repo: Option<String>, workspace: Option<String>, web: bool) -> Result<()> {
    let (ws, r) = ctx.resolve_workspace_repo(workspace.as_deref(), repo.as_deref())?;
    let repository = ctx.client.get_repository(&ws, &r).await?;

    if web {
        if let Some(links) = &repository.links {
            if let Some(html) = &links.html {
                open::that(&html.href)?;
                ctx.printer.success(&format!("Opened {} in browser", html.href));
                return Ok(());
            }
        }
        anyhow::bail!("Could not find repository URL");
    }

    if ctx.printer.is_json() {
        ctx.printer.print(&repository)?;
    } else {
        println!("Repository: {}", repository.full_name());
        println!(
            "Description: {}",
            repository.description.as_deref().unwrap_or("-")
        );
        println!(
            "Private: {}",
            if repository.is_private.unwrap_or(false) {
                "Yes"
            } else {
                "No"
            }
        );
        println!(
            "Language: {}",
            repository.language.as_deref().unwrap_or("-")
        );
        println!(
            "Main branch: {}",
            repository
                .mainbranch
                .as_ref()
                .and_then(|b| b.name.clone())
                .unwrap_or_else(|| "-".to_string())
        );
        println!(
            "Size: {}",
            utils::format_size(repository.size)
        );
        println!("Created: {}", utils::format_time(repository.created_on.as_ref()));
        println!("Updated: {}", utils::format_time(repository.updated_on.as_ref()));

        if let Some(owner) = &repository.owner {
            println!("Owner: {}", owner.name());
        }

        // Clone URLs
        if let Some(https) = repository.clone_url_https() {
            println!("\nClone (HTTPS): {}", https);
        }
        if let Some(ssh) = repository.clone_url_ssh() {
            println!("Clone (SSH): {}", ssh);
        }

        // Links
        if let Some(links) = &repository.links {
            if let Some(html) = &links.html {
                println!("\nURL: {}", html.href);
            }
        }
    }

    Ok(())
}

async fn create(
    ctx: Context,
    name: String,
    workspace: Option<String>,
    project: Option<String>,
    description: Option<String>,
    private: bool,
    public: bool,
    language: Option<String>,
    has_issues: bool,
    has_wiki: bool,
) -> Result<()> {
    let ws = ctx.resolve_workspace(workspace.as_deref())?;

    let is_private = if public {
        Some(false)
    } else if private {
        Some(true)
    } else {
        Some(true) // default to private
    };

    let request = CreateRepository {
        scm: "git".to_string(),
        name: Some(name.clone()),
        description,
        is_private,
        fork_policy: None,
        language,
        has_issues: if has_issues { Some(true) } else { None },
        has_wiki: if has_wiki { Some(true) } else { None },
        project: project.map(|key| ProjectRef { key }),
        mainbranch: None,
    };

    let repo = ctx.client.create_repository(&ws, &name, &request).await?;

    if ctx.printer.is_json() {
        ctx.printer.print(&repo)?;
    } else {
        ctx.printer.success(&format!(
            "Created repository: {}",
            repo.full_name()
        ));

        if let Some(https) = repo.clone_url_https() {
            println!("Clone: git clone {}", https);
        }
    }

    Ok(())
}

async fn delete(
    ctx: Context,
    repo: Option<String>,
    workspace: Option<String>,
    yes: bool,
) -> Result<()> {
    let (ws, r) = ctx.resolve_workspace_repo(workspace.as_deref(), repo.as_deref())?;

    if !yes {
        let confirm: bool = dialoguer::Confirm::new()
            .with_prompt(format!(
                "Are you sure you want to delete {}/{}? This action cannot be undone.",
                ws, r
            ))
            .default(false)
            .interact()?;

        if !confirm {
            ctx.printer.info("Cancelled");
            return Ok(());
        }
    }

    ctx.client.delete_repository(&ws, &r).await?;
    ctx.printer.success(&format!("Deleted repository: {}/{}", ws, r));

    Ok(())
}

async fn clone(
    ctx: Context,
    repository: String,
    directory: Option<String>,
    ssh: bool,
) -> Result<()> {
    // Parse repository argument (can be workspace/repo or just repo)
    let (ws, r) = if repository.contains('/') {
        let parts: Vec<&str> = repository.split('/').collect();
        (parts[0].to_string(), parts[1].to_string())
    } else {
        let ws = ctx.resolve_workspace(None)?;
        (ws, repository)
    };

    let repo = ctx.client.get_repository(&ws, &r).await?;

    let clone_url = if ssh {
        repo.clone_url_ssh()
            .ok_or_else(|| anyhow::anyhow!("SSH clone URL not available"))?
    } else {
        repo.clone_url_https()
            .ok_or_else(|| anyhow::anyhow!("HTTPS clone URL not available"))?
    };

    ctx.printer.info(&format!("Cloning {}...", clone_url));
    utils::clone_repo(&clone_url, directory.as_deref())?;
    ctx.printer.success("Repository cloned successfully");

    Ok(())
}

async fn fork(
    ctx: Context,
    repo: Option<String>,
    workspace: Option<String>,
    name: Option<String>,
    target_workspace: Option<String>,
    project: Option<String>,
) -> Result<()> {
    let (ws, r) = ctx.resolve_workspace_repo(workspace.as_deref(), repo.as_deref())?;

    let request = ForkRepository {
        name,
        workspace: target_workspace.map(|slug| crate::models::WorkspaceRef { slug }),
        description: None,
        is_private: None,
        language: None,
        project: project.map(|key| ProjectRef { key }),
    };

    let forked = ctx.client.fork_repository(&ws, &r, &request).await?;

    if ctx.printer.is_json() {
        ctx.printer.print(&forked)?;
    } else {
        ctx.printer.success(&format!(
            "Forked {}/{} to {}",
            ws,
            r,
            forked.full_name()
        ));
    }

    Ok(())
}

async fn forks(ctx: Context, repo: Option<String>, workspace: Option<String>) -> Result<()> {
    let (ws, r) = ctx.resolve_workspace_repo(workspace.as_deref(), repo.as_deref())?;
    let forks = ctx.client.list_forks(&ws, &r).await?;

    if ctx.printer.is_json() {
        ctx.printer.print_list(&forks.values)?;
    } else {
        let mut table = TableData::new(vec!["Name", "Owner", "Updated"]);

        for fork in &forks.values {
            table.add_row(vec![
                fork.full_name(),
                fork.owner
                    .as_ref()
                    .map(|o| o.name())
                    .unwrap_or_else(|| "-".to_string()),
                utils::format_time(fork.updated_on.as_ref()),
            ]);
        }

        ctx.printer.print_table(&table)?;
    }

    Ok(())
}

async fn clone_url(ctx: Context, repo: Option<String>, workspace: Option<String>) -> Result<()> {
    let (ws, r) = ctx.resolve_workspace_repo(workspace.as_deref(), repo.as_deref())?;
    let repository = ctx.client.get_repository(&ws, &r).await?;

    if ctx.printer.is_json() {
        let urls = serde_json::json!({
            "https": repository.clone_url_https(),
            "ssh": repository.clone_url_ssh()
        });
        ctx.printer.print(&urls)?;
    } else {
        if let Some(https) = repository.clone_url_https() {
            println!("HTTPS: {}", https);
        }
        if let Some(ssh) = repository.clone_url_ssh() {
            println!("SSH:   {}", ssh);
        }
    }

    Ok(())
}

async fn deploy_keys(ctx: Context, repo: Option<String>, workspace: Option<String>) -> Result<()> {
    let (ws, r) = ctx.resolve_workspace_repo(workspace.as_deref(), repo.as_deref())?;
    let keys = ctx.client.list_deploy_keys(&ws, &r).await?;

    if ctx.printer.is_json() {
        ctx.printer.print_list(&keys.values)?;
    } else {
        let mut table = TableData::new(vec!["ID", "Label", "Added"]);

        for key in &keys.values {
            table.add_row(vec![
                key.id.map(|id| id.to_string()).unwrap_or_default(),
                key.label.clone().unwrap_or_default(),
                utils::format_time(key.added_on.as_ref()),
            ]);
        }

        ctx.printer.print_table(&table)?;
    }

    Ok(())
}

async fn add_deploy_key(
    ctx: Context,
    repo: Option<String>,
    workspace: Option<String>,
    key: String,
    label: String,
) -> Result<()> {
    let (ws, r) = ctx.resolve_workspace_repo(workspace.as_deref(), repo.as_deref())?;
    let deploy_key = ctx.client.add_deploy_key(&ws, &r, &key, &label).await?;

    if ctx.printer.is_json() {
        ctx.printer.print(&deploy_key)?;
    } else {
        ctx.printer.success(&format!("Added deploy key: {}", label));
    }

    Ok(())
}

async fn default_reviewers(
    ctx: Context,
    repo: Option<String>,
    workspace: Option<String>,
) -> Result<()> {
    let (ws, r) = ctx.resolve_workspace_repo(workspace.as_deref(), repo.as_deref())?;
    let reviewers = ctx.client.list_default_reviewers(&ws, &r).await?;

    if ctx.printer.is_json() {
        ctx.printer.print_list(&reviewers.values)?;
    } else {
        let mut table = TableData::new(vec!["Name", "Username", "UUID"]);

        for reviewer in &reviewers.values {
            table.add_row(vec![
                reviewer.display_name.clone().unwrap_or_default(),
                reviewer.username.clone().unwrap_or_default(),
                reviewer.uuid.clone().unwrap_or_default(),
            ]);
        }

        ctx.printer.print_table(&table)?;
    }

    Ok(())
}

async fn sync(
    ctx: Context,
    _repo: Option<String>,
    _workspace: Option<String>,
    _branch: Option<String>,
) -> Result<()> {
    // This would need to pull from the parent repo
    ctx.printer.info("Sync functionality requires git operations.");
    ctx.printer.info("Please use 'git fetch upstream && git merge upstream/main' to sync with upstream.");
    Ok(())
}
