use anyhow::Result;
use clap::Subcommand;

use crate::models::CreateCommitStatus;
use crate::output::TableData;
use crate::utils;

use super::Context;

#[derive(Subcommand, Debug)]
pub enum CommitCommands {
    /// List commits
    List {
        /// Revision (branch, tag, or commit)
        #[arg(short = 'R', long)]
        revision: Option<String>,

        /// Filter by path
        #[arg(short, long)]
        path: Option<String>,

        /// Repository slug
        #[arg(short, long)]
        repo: Option<String>,

        /// Workspace slug
        #[arg(short, long)]
        workspace: Option<String>,

        /// Page number
        #[arg(long)]
        page: Option<u32>,

        /// Items per page
        #[arg(long)]
        limit: Option<u32>,
    },

    /// View commit details
    View {
        /// Commit hash
        commit: String,

        /// Repository slug
        #[arg(short, long)]
        repo: Option<String>,

        /// Workspace slug
        #[arg(short, long)]
        workspace: Option<String>,
    },

    /// Show commit diff
    Diff {
        /// Commit hash
        commit: String,

        /// Repository slug
        #[arg(short, long)]
        repo: Option<String>,

        /// Workspace slug
        #[arg(short, long)]
        workspace: Option<String>,
    },

    /// Compare two commits
    Compare {
        /// From commit/branch
        from: String,

        /// To commit/branch
        to: String,

        /// Repository slug
        #[arg(short, long)]
        repo: Option<String>,

        /// Workspace slug
        #[arg(short, long)]
        workspace: Option<String>,
    },

    /// List commit statuses (build statuses)
    Statuses {
        /// Commit hash
        commit: String,

        /// Repository slug
        #[arg(short, long)]
        repo: Option<String>,

        /// Workspace slug
        #[arg(short, long)]
        workspace: Option<String>,
    },

    /// Create a commit status (for CI integration)
    SetStatus {
        /// Commit hash
        commit: String,

        /// Status state (SUCCESSFUL, FAILED, INPROGRESS, STOPPED)
        #[arg(short, long)]
        state: String,

        /// Status key (unique identifier)
        #[arg(short, long)]
        key: String,

        /// Status name
        #[arg(short, long)]
        name: Option<String>,

        /// URL to link to
        #[arg(short, long)]
        url: Option<String>,

        /// Description
        #[arg(short, long)]
        description: Option<String>,

        /// Repository slug
        #[arg(short, long)]
        repo: Option<String>,

        /// Workspace slug
        #[arg(short, long)]
        workspace: Option<String>,
    },
}

pub async fn execute(cmd: CommitCommands, ctx: Context) -> Result<()> {
    match cmd {
        CommitCommands::List {
            revision,
            path,
            repo,
            workspace,
            page,
            limit,
        } => list(ctx, revision, path, repo, workspace, page, limit).await,
        CommitCommands::View {
            commit,
            repo,
            workspace,
        } => view(ctx, commit, repo, workspace).await,
        CommitCommands::Diff {
            commit,
            repo,
            workspace,
        } => diff(ctx, commit, repo, workspace).await,
        CommitCommands::Compare {
            from,
            to,
            repo,
            workspace,
        } => compare(ctx, from, to, repo, workspace).await,
        CommitCommands::Statuses {
            commit,
            repo,
            workspace,
        } => statuses(ctx, commit, repo, workspace).await,
        CommitCommands::SetStatus {
            commit,
            state,
            key,
            name,
            url,
            description,
            repo,
            workspace,
        } => set_status(ctx, commit, state, key, name, url, description, repo, workspace).await,
    }
}

async fn list(
    ctx: Context,
    revision: Option<String>,
    path: Option<String>,
    repo: Option<String>,
    workspace: Option<String>,
    page: Option<u32>,
    limit: Option<u32>,
) -> Result<()> {
    let (ws, r) = ctx.resolve_workspace_repo(workspace.as_deref(), repo.as_deref())?;
    let commits = ctx
        .client
        .list_commits(&ws, &r, revision.as_deref(), path.as_deref(), page, limit)
        .await?;

    if ctx.printer.is_json() {
        ctx.printer.print_list(&commits.values)?;
    } else {
        let mut table = TableData::new(vec!["Hash", "Message", "Author", "Date"]);

        for commit in &commits.values {
            table.add_row(vec![
                commit.short_hash(),
                commit.subject(),
                commit
                    .author
                    .as_ref()
                    .and_then(|a| a.user.as_ref())
                    .map(|u| u.name())
                    .or_else(|| commit.author.as_ref().and_then(|a| a.raw.clone()))
                    .unwrap_or_default(),
                utils::format_time(commit.date.as_ref()),
            ]);
        }

        ctx.printer.print_table(&table)?;
    }

    Ok(())
}

async fn view(ctx: Context, commit: String, repo: Option<String>, workspace: Option<String>) -> Result<()> {
    let (ws, r) = ctx.resolve_workspace_repo(workspace.as_deref(), repo.as_deref())?;
    let commit_info = ctx.client.get_commit(&ws, &r, &commit).await?;

    if ctx.printer.is_json() {
        ctx.printer.print(&commit_info)?;
    } else {
        println!(
            "Commit: {}",
            commit_info.hash.as_deref().unwrap_or("-")
        );
        println!("Date: {}", utils::format_time(commit_info.date.as_ref()));

        if let Some(author) = &commit_info.author {
            if let Some(user) = &author.user {
                println!("Author: {}", user.name());
            } else if let Some(raw) = &author.raw {
                println!("Author: {}", raw);
            }
        }

        if let Some(parents) = &commit_info.parents {
            let parent_hashes: Vec<String> = parents
                .iter()
                .filter_map(|p| p.hash.clone())
                .map(|h| h.chars().take(7).collect())
                .collect();
            if !parent_hashes.is_empty() {
                println!("Parents: {}", parent_hashes.join(", "));
            }
        }

        if let Some(message) = &commit_info.message {
            println!("\n{}", message);
        }

        if let Some(links) = &commit_info.links {
            if let Some(html) = &links.html {
                println!("\nURL: {}", html.href);
            }
        }
    }

    Ok(())
}

async fn diff(ctx: Context, commit: String, repo: Option<String>, workspace: Option<String>) -> Result<()> {
    let (ws, r) = ctx.resolve_workspace_repo(workspace.as_deref(), repo.as_deref())?;
    let diff_content = ctx.client.get_commit_diff(&ws, &r, &commit).await?;

    if ctx.printer.is_json() {
        ctx.printer.print(&serde_json::json!({ "diff": diff_content }))?;
    } else {
        println!("{}", diff_content);
    }

    Ok(())
}

async fn compare(
    ctx: Context,
    from: String,
    to: String,
    repo: Option<String>,
    workspace: Option<String>,
) -> Result<()> {
    let (ws, r) = ctx.resolve_workspace_repo(workspace.as_deref(), repo.as_deref())?;
    let diff_content = ctx.client.get_diff_between(&ws, &r, &from, &to).await?;

    if ctx.printer.is_json() {
        ctx.printer.print(&serde_json::json!({
            "from": from,
            "to": to,
            "diff": diff_content
        }))?;
    } else {
        println!("{}", diff_content);
    }

    Ok(())
}

async fn statuses(ctx: Context, commit: String, repo: Option<String>, workspace: Option<String>) -> Result<()> {
    let (ws, r) = ctx.resolve_workspace_repo(workspace.as_deref(), repo.as_deref())?;
    let statuses = ctx.client.list_commit_statuses(&ws, &r, &commit).await?;

    if ctx.printer.is_json() {
        ctx.printer.print_list(&statuses.values)?;
    } else {
        let mut table = TableData::new(vec!["Key", "Name", "State", "Description", "Updated"]);

        for status in &statuses.values {
            table.add_row(vec![
                status.key.clone().unwrap_or_default(),
                status.name.clone().unwrap_or_default(),
                status
                    .state
                    .as_ref()
                    .map(|s| s.to_string())
                    .unwrap_or_default(),
                status.description.clone().unwrap_or_default(),
                utils::format_time(status.updated_on.as_ref()),
            ]);
        }

        ctx.printer.print_table(&table)?;
    }

    Ok(())
}

async fn set_status(
    ctx: Context,
    commit: String,
    state: String,
    key: String,
    name: Option<String>,
    url: Option<String>,
    description: Option<String>,
    repo: Option<String>,
    workspace: Option<String>,
) -> Result<()> {
    let (ws, r) = ctx.resolve_workspace_repo(workspace.as_deref(), repo.as_deref())?;

    let request = CreateCommitStatus {
        state: state.to_uppercase(),
        key,
        name,
        url,
        refname: None,
        description,
    };

    let status = ctx
        .client
        .create_commit_status(&ws, &r, &commit, &request)
        .await?;

    if ctx.printer.is_json() {
        ctx.printer.print(&status)?;
    } else {
        ctx.printer.success(&format!(
            "Set status '{}' to {} for commit {}",
            status.key.as_deref().unwrap_or("-"),
            status.state.map(|s| s.to_string()).unwrap_or_default(),
            &commit[..7.min(commit.len())]
        ));
    }

    Ok(())
}
