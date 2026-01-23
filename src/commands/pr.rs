use anyhow::Result;
use clap::Subcommand;

use crate::models::{
    BranchName, Content, CreateComment, CreatePullRequest, MergePullRequest,
    PrUserRef, PullRequestBranchRef, UpdatePullRequest,
};
use crate::output::TableData;
use crate::utils;

use super::Context;

#[derive(Subcommand, Debug)]
pub enum PrCommands {
    /// List pull requests
    List {
        /// Repository slug
        #[arg(short, long)]
        repo: Option<String>,

        /// Workspace slug
        #[arg(short, long)]
        workspace: Option<String>,

        /// Filter by state (OPEN, MERGED, DECLINED, SUPERSEDED)
        #[arg(short, long, default_value = "OPEN")]
        state: String,

        /// Page number
        #[arg(long)]
        page: Option<u32>,

        /// Items per page
        #[arg(long)]
        limit: Option<u32>,
    },

    /// View a pull request
    View {
        /// Pull request ID
        pr_id: u64,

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

    /// Create a pull request
    Create {
        /// Pull request title
        #[arg(short, long)]
        title: String,

        /// Source branch
        #[arg(short, long)]
        source: Option<String>,

        /// Destination branch
        #[arg(short, long)]
        destination: Option<String>,

        /// Pull request description
        #[arg(short = 'b', long)]
        body: Option<String>,

        /// Repository slug
        #[arg(short, long)]
        repo: Option<String>,

        /// Workspace slug
        #[arg(short, long)]
        workspace: Option<String>,

        /// Reviewers (comma-separated UUIDs)
        #[arg(long)]
        reviewers: Option<String>,

        /// Close source branch after merge
        #[arg(long)]
        close_source: bool,

        /// Create as draft (not supported in Bitbucket, but kept for CLI compatibility)
        #[arg(long)]
        draft: bool,
    },

    /// Update a pull request
    Edit {
        /// Pull request ID
        pr_id: u64,

        /// New title
        #[arg(short, long)]
        title: Option<String>,

        /// New description
        #[arg(short = 'b', long)]
        body: Option<String>,

        /// Repository slug
        #[arg(short, long)]
        repo: Option<String>,

        /// Workspace slug
        #[arg(short, long)]
        workspace: Option<String>,
    },

    /// Merge a pull request
    Merge {
        /// Pull request ID
        pr_id: u64,

        /// Repository slug
        #[arg(short, long)]
        repo: Option<String>,

        /// Workspace slug
        #[arg(short, long)]
        workspace: Option<String>,

        /// Merge commit message
        #[arg(short, long)]
        message: Option<String>,

        /// Merge strategy (merge_commit, squash, fast_forward)
        #[arg(long)]
        strategy: Option<String>,

        /// Close source branch after merge
        #[arg(long)]
        close_source: bool,

        /// Delete source branch after merge (alias for close-source)
        #[arg(long)]
        delete_branch: bool,
    },

    /// Decline a pull request
    Decline {
        /// Pull request ID
        pr_id: u64,

        /// Repository slug
        #[arg(short, long)]
        repo: Option<String>,

        /// Workspace slug
        #[arg(short, long)]
        workspace: Option<String>,
    },

    /// Approve a pull request
    Approve {
        /// Pull request ID
        pr_id: u64,

        /// Repository slug
        #[arg(short, long)]
        repo: Option<String>,

        /// Workspace slug
        #[arg(short, long)]
        workspace: Option<String>,
    },

    /// Remove approval from a pull request
    Unapprove {
        /// Pull request ID
        pr_id: u64,

        /// Repository slug
        #[arg(short, long)]
        repo: Option<String>,

        /// Workspace slug
        #[arg(short, long)]
        workspace: Option<String>,
    },

    /// Request changes on a pull request
    RequestChanges {
        /// Pull request ID
        pr_id: u64,

        /// Repository slug
        #[arg(short, long)]
        repo: Option<String>,

        /// Workspace slug
        #[arg(short, long)]
        workspace: Option<String>,
    },

    /// Show pull request diff
    Diff {
        /// Pull request ID
        pr_id: u64,

        /// Repository slug
        #[arg(short, long)]
        repo: Option<String>,

        /// Workspace slug
        #[arg(short, long)]
        workspace: Option<String>,
    },

    /// Show changed files in a pull request
    Files {
        /// Pull request ID
        pr_id: u64,

        /// Repository slug
        #[arg(short, long)]
        repo: Option<String>,

        /// Workspace slug
        #[arg(short, long)]
        workspace: Option<String>,
    },

    /// List commits in a pull request
    Commits {
        /// Pull request ID
        pr_id: u64,

        /// Repository slug
        #[arg(short, long)]
        repo: Option<String>,

        /// Workspace slug
        #[arg(short, long)]
        workspace: Option<String>,
    },

    /// List comments on a pull request
    Comments {
        /// Pull request ID
        pr_id: u64,

        /// Repository slug
        #[arg(short, long)]
        repo: Option<String>,

        /// Workspace slug
        #[arg(short, long)]
        workspace: Option<String>,
    },

    /// Add a comment to a pull request
    Comment {
        /// Pull request ID
        pr_id: u64,

        /// Comment body
        #[arg(short, long)]
        body: String,

        /// Repository slug
        #[arg(short, long)]
        repo: Option<String>,

        /// Workspace slug
        #[arg(short, long)]
        workspace: Option<String>,

        /// Reply to comment ID
        #[arg(long)]
        reply_to: Option<u64>,
    },

    /// Show activity on a pull request
    Activity {
        /// Pull request ID
        pr_id: u64,

        /// Repository slug
        #[arg(short, long)]
        repo: Option<String>,

        /// Workspace slug
        #[arg(short, long)]
        workspace: Option<String>,
    },

    /// Checkout a pull request locally
    Checkout {
        /// Pull request ID
        pr_id: u64,

        /// Repository slug
        #[arg(short, long)]
        repo: Option<String>,

        /// Workspace slug
        #[arg(short, long)]
        workspace: Option<String>,
    },
}

pub async fn execute(cmd: PrCommands, ctx: Context) -> Result<()> {
    match cmd {
        PrCommands::List {
            repo,
            workspace,
            state,
            page,
            limit,
        } => list(ctx, repo, workspace, state, page, limit).await,
        PrCommands::View {
            pr_id,
            repo,
            workspace,
            web,
        } => view(ctx, pr_id, repo, workspace, web).await,
        PrCommands::Create {
            title,
            source,
            destination,
            body,
            repo,
            workspace,
            reviewers,
            close_source,
            draft: _,
        } => create(ctx, title, source, destination, body, repo, workspace, reviewers, close_source).await,
        PrCommands::Edit {
            pr_id,
            title,
            body,
            repo,
            workspace,
        } => edit(ctx, pr_id, title, body, repo, workspace).await,
        PrCommands::Merge {
            pr_id,
            repo,
            workspace,
            message,
            strategy,
            close_source,
            delete_branch,
        } => merge(ctx, pr_id, repo, workspace, message, strategy, close_source || delete_branch).await,
        PrCommands::Decline {
            pr_id,
            repo,
            workspace,
        } => decline(ctx, pr_id, repo, workspace).await,
        PrCommands::Approve {
            pr_id,
            repo,
            workspace,
        } => approve(ctx, pr_id, repo, workspace).await,
        PrCommands::Unapprove {
            pr_id,
            repo,
            workspace,
        } => unapprove(ctx, pr_id, repo, workspace).await,
        PrCommands::RequestChanges {
            pr_id,
            repo,
            workspace,
        } => request_changes(ctx, pr_id, repo, workspace).await,
        PrCommands::Diff {
            pr_id,
            repo,
            workspace,
        } => diff(ctx, pr_id, repo, workspace).await,
        PrCommands::Files {
            pr_id,
            repo,
            workspace,
        } => files(ctx, pr_id, repo, workspace).await,
        PrCommands::Commits {
            pr_id,
            repo,
            workspace,
        } => commits(ctx, pr_id, repo, workspace).await,
        PrCommands::Comments {
            pr_id,
            repo,
            workspace,
        } => comments(ctx, pr_id, repo, workspace).await,
        PrCommands::Comment {
            pr_id,
            body,
            repo,
            workspace,
            reply_to,
        } => comment(ctx, pr_id, body, repo, workspace, reply_to).await,
        PrCommands::Activity {
            pr_id,
            repo,
            workspace,
        } => activity(ctx, pr_id, repo, workspace).await,
        PrCommands::Checkout {
            pr_id,
            repo,
            workspace,
        } => checkout(ctx, pr_id, repo, workspace).await,
    }
}

async fn list(
    ctx: Context,
    repo: Option<String>,
    workspace: Option<String>,
    state: String,
    page: Option<u32>,
    limit: Option<u32>,
) -> Result<()> {
    let (ws, r) = ctx.resolve_workspace_repo(workspace.as_deref(), repo.as_deref())?;
    let prs = ctx
        .client
        .list_pull_requests(&ws, &r, Some(&state), page, limit)
        .await?;

    if ctx.printer.is_json() {
        ctx.printer.print_list(&prs.values)?;
    } else {
        let mut table = TableData::new(vec!["ID", "Title", "Author", "Source", "Destination", "Updated"]);

        for pr in &prs.values {
            table.add_row(vec![
                pr.id.map(|id| format!("#{}", id)).unwrap_or_default(),
                pr.title.clone().unwrap_or_default(),
                pr.author.as_ref().map(|a| a.name()).unwrap_or_default(),
                pr.source
                    .as_ref()
                    .and_then(|s| s.branch.as_ref())
                    .and_then(|b| b.name.clone())
                    .unwrap_or_default(),
                pr.destination
                    .as_ref()
                    .and_then(|d| d.branch.as_ref())
                    .and_then(|b| b.name.clone())
                    .unwrap_or_default(),
                utils::format_time(pr.updated_on.as_ref()),
            ]);
        }

        ctx.printer.print_table(&table)?;
    }

    Ok(())
}

async fn view(
    ctx: Context,
    pr_id: u64,
    repo: Option<String>,
    workspace: Option<String>,
    web: bool,
) -> Result<()> {
    let (ws, r) = ctx.resolve_workspace_repo(workspace.as_deref(), repo.as_deref())?;
    let pr = ctx.client.get_pull_request(&ws, &r, pr_id).await?;

    if web {
        if let Some(links) = &pr.links {
            if let Some(html) = &links.html {
                open::that(&html.href)?;
                ctx.printer.success(&format!("Opened PR #{} in browser", pr_id));
                return Ok(());
            }
        }
        anyhow::bail!("Could not find PR URL");
    }

    if ctx.printer.is_json() {
        ctx.printer.print(&pr)?;
    } else {
        println!("PR #{}: {}", pr.number(), pr.title.as_deref().unwrap_or("-"));
        println!("State: {}", pr.state_str());
        println!(
            "Author: {}",
            pr.author.as_ref().map(|a| a.name()).unwrap_or_default()
        );
        println!(
            "Source: {}",
            pr.source
                .as_ref()
                .and_then(|s| s.branch.as_ref())
                .and_then(|b| b.name.clone())
                .unwrap_or_default()
        );
        println!(
            "Destination: {}",
            pr.destination
                .as_ref()
                .and_then(|d| d.branch.as_ref())
                .and_then(|b| b.name.clone())
                .unwrap_or_default()
        );
        println!("Created: {}", utils::format_time(pr.created_on.as_ref()));
        println!("Updated: {}", utils::format_time(pr.updated_on.as_ref()));

        if let Some(desc) = &pr.description {
            println!("\nDescription:\n{}", desc);
        }

        if let Some(reviewers) = &pr.reviewers {
            if !reviewers.is_empty() {
                println!(
                    "\nReviewers: {}",
                    reviewers
                        .iter()
                        .map(|r| r.name())
                        .collect::<Vec<_>>()
                        .join(", ")
                );
            }
        }

        if let Some(participants) = &pr.participants {
            let approved: Vec<_> = participants
                .iter()
                .filter(|p| p.approved.unwrap_or(false))
                .collect();
            if !approved.is_empty() {
                println!(
                    "Approved by: {}",
                    approved
                        .iter()
                        .filter_map(|p| p.user.as_ref().map(|u| u.name()))
                        .collect::<Vec<_>>()
                        .join(", ")
                );
            }
        }

        if let Some(links) = &pr.links {
            if let Some(html) = &links.html {
                println!("\nURL: {}", html.href);
            }
        }
    }

    Ok(())
}

async fn create(
    ctx: Context,
    title: String,
    source: Option<String>,
    destination: Option<String>,
    body: Option<String>,
    repo: Option<String>,
    workspace: Option<String>,
    reviewers: Option<String>,
    close_source: bool,
) -> Result<()> {
    let (ws, r) = ctx.resolve_workspace_repo(workspace.as_deref(), repo.as_deref())?;

    // Get source branch from current branch if not specified
    let source_branch = match source {
        Some(s) => s,
        None => utils::current_branch()?,
    };

    let request = CreatePullRequest {
        title,
        description: body,
        source: PullRequestBranchRef {
            branch: BranchName {
                name: source_branch.clone(),
            },
            repository: None,
        },
        destination: destination.map(|d| PullRequestBranchRef {
            branch: BranchName { name: d },
            repository: None,
        }),
        reviewers: reviewers.map(|r| {
            r.split(',')
                .map(|uuid| PrUserRef {
                    uuid: uuid.trim().to_string(),
                })
                .collect()
        }),
        close_source_branch: if close_source { Some(true) } else { None },
    };

    let pr = ctx.client.create_pull_request(&ws, &r, &request).await?;

    if ctx.printer.is_json() {
        ctx.printer.print(&pr)?;
    } else {
        ctx.printer.success(&format!(
            "Created PR #{}: {}",
            pr.number(),
            pr.title.as_deref().unwrap_or("-")
        ));

        if let Some(links) = &pr.links {
            if let Some(html) = &links.html {
                println!("URL: {}", html.href);
            }
        }
    }

    Ok(())
}

async fn edit(
    ctx: Context,
    pr_id: u64,
    title: Option<String>,
    body: Option<String>,
    repo: Option<String>,
    workspace: Option<String>,
) -> Result<()> {
    let (ws, r) = ctx.resolve_workspace_repo(workspace.as_deref(), repo.as_deref())?;

    let request = UpdatePullRequest {
        title,
        description: body,
        ..Default::default()
    };

    let pr = ctx.client.update_pull_request(&ws, &r, pr_id, &request).await?;

    if ctx.printer.is_json() {
        ctx.printer.print(&pr)?;
    } else {
        ctx.printer.success(&format!("Updated PR #{}", pr_id));
    }

    Ok(())
}

async fn merge(
    ctx: Context,
    pr_id: u64,
    repo: Option<String>,
    workspace: Option<String>,
    message: Option<String>,
    strategy: Option<String>,
    close_source: bool,
) -> Result<()> {
    let (ws, r) = ctx.resolve_workspace_repo(workspace.as_deref(), repo.as_deref())?;

    let request = MergePullRequest {
        message,
        close_source_branch: if close_source { Some(true) } else { None },
        merge_strategy: strategy,
    };

    let pr = ctx.client.merge_pull_request(&ws, &r, pr_id, &request).await?;

    if ctx.printer.is_json() {
        ctx.printer.print(&pr)?;
    } else {
        ctx.printer.success(&format!("Merged PR #{}", pr_id));
    }

    Ok(())
}

async fn decline(ctx: Context, pr_id: u64, repo: Option<String>, workspace: Option<String>) -> Result<()> {
    let (ws, r) = ctx.resolve_workspace_repo(workspace.as_deref(), repo.as_deref())?;

    let pr = ctx.client.decline_pull_request(&ws, &r, pr_id).await?;

    if ctx.printer.is_json() {
        ctx.printer.print(&pr)?;
    } else {
        ctx.printer.success(&format!("Declined PR #{}", pr_id));
    }

    Ok(())
}

async fn approve(ctx: Context, pr_id: u64, repo: Option<String>, workspace: Option<String>) -> Result<()> {
    let (ws, r) = ctx.resolve_workspace_repo(workspace.as_deref(), repo.as_deref())?;

    let participant = ctx.client.approve_pull_request(&ws, &r, pr_id).await?;

    if ctx.printer.is_json() {
        ctx.printer.print(&participant)?;
    } else {
        ctx.printer.success(&format!("Approved PR #{}", pr_id));
    }

    Ok(())
}

async fn unapprove(ctx: Context, pr_id: u64, repo: Option<String>, workspace: Option<String>) -> Result<()> {
    let (ws, r) = ctx.resolve_workspace_repo(workspace.as_deref(), repo.as_deref())?;

    ctx.client.unapprove_pull_request(&ws, &r, pr_id).await?;

    ctx.printer.success(&format!("Removed approval from PR #{}", pr_id));

    Ok(())
}

async fn request_changes(ctx: Context, pr_id: u64, repo: Option<String>, workspace: Option<String>) -> Result<()> {
    let (ws, r) = ctx.resolve_workspace_repo(workspace.as_deref(), repo.as_deref())?;

    let participant = ctx.client.request_changes(&ws, &r, pr_id).await?;

    if ctx.printer.is_json() {
        ctx.printer.print(&participant)?;
    } else {
        ctx.printer.success(&format!("Requested changes on PR #{}", pr_id));
    }

    Ok(())
}

async fn diff(ctx: Context, pr_id: u64, repo: Option<String>, workspace: Option<String>) -> Result<()> {
    let (ws, r) = ctx.resolve_workspace_repo(workspace.as_deref(), repo.as_deref())?;

    let diff_content = ctx.client.get_pull_request_diff(&ws, &r, pr_id).await?;

    if ctx.printer.is_json() {
        ctx.printer.print(&serde_json::json!({ "diff": diff_content }))?;
    } else {
        println!("{}", diff_content);
    }

    Ok(())
}

async fn files(ctx: Context, pr_id: u64, repo: Option<String>, workspace: Option<String>) -> Result<()> {
    let (ws, r) = ctx.resolve_workspace_repo(workspace.as_deref(), repo.as_deref())?;

    let diffstat = ctx.client.get_pull_request_diffstat(&ws, &r, pr_id).await?;

    if ctx.printer.is_json() {
        ctx.printer.print_list(&diffstat.values)?;
    } else {
        let mut table = TableData::new(vec!["Status", "File", "Added", "Removed"]);

        for file in &diffstat.values {
            let path = file
                .new
                .as_ref()
                .or(file.old.as_ref())
                .and_then(|f| f.path.clone())
                .unwrap_or_default();

            table.add_row(vec![
                file.status.clone().unwrap_or_default(),
                path,
                file.lines_added.map(|n| format!("+{}", n)).unwrap_or_default(),
                file.lines_removed.map(|n| format!("-{}", n)).unwrap_or_default(),
            ]);
        }

        ctx.printer.print_table(&table)?;
    }

    Ok(())
}

async fn commits(ctx: Context, pr_id: u64, repo: Option<String>, workspace: Option<String>) -> Result<()> {
    let (ws, r) = ctx.resolve_workspace_repo(workspace.as_deref(), repo.as_deref())?;

    let commits = ctx.client.list_pull_request_commits(&ws, &r, pr_id).await?;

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
                    .unwrap_or_default(),
                utils::format_time(commit.date.as_ref()),
            ]);
        }

        ctx.printer.print_table(&table)?;
    }

    Ok(())
}

async fn comments(ctx: Context, pr_id: u64, repo: Option<String>, workspace: Option<String>) -> Result<()> {
    let (ws, r) = ctx.resolve_workspace_repo(workspace.as_deref(), repo.as_deref())?;

    let comments = ctx.client.list_pull_request_comments(&ws, &r, pr_id).await?;

    if ctx.printer.is_json() {
        ctx.printer.print_list(&comments.values)?;
    } else {
        for comment in &comments.values {
            if comment.deleted.unwrap_or(false) {
                continue;
            }

            println!(
                "--- Comment #{} by {} ({})",
                comment.id.unwrap_or(0),
                comment.user.as_ref().map(|u| u.name()).unwrap_or_default(),
                utils::format_time(comment.created_on.as_ref())
            );

            if let Some(inline) = &comment.inline_comment {
                if let Some(path) = &inline.path {
                    println!("File: {}", path);
                }
            }

            if let Some(content) = &comment.content {
                if let Some(raw) = &content.raw {
                    println!("{}\n", raw);
                }
            }
        }
    }

    Ok(())
}

async fn comment(
    ctx: Context,
    pr_id: u64,
    body: String,
    repo: Option<String>,
    workspace: Option<String>,
    reply_to: Option<u64>,
) -> Result<()> {
    let (ws, r) = ctx.resolve_workspace_repo(workspace.as_deref(), repo.as_deref())?;

    let request = CreateComment {
        content: Content {
            raw: Some(body),
            markup: Some("markdown".to_string()),
            html: None,
        },
        parent: reply_to.map(|id| crate::models::ParentRef { id }),
        inline_comment: None,
    };

    let comment = ctx
        .client
        .create_pull_request_comment(&ws, &r, pr_id, &request)
        .await?;

    if ctx.printer.is_json() {
        ctx.printer.print(&comment)?;
    } else {
        ctx.printer.success(&format!(
            "Added comment #{} to PR #{}",
            comment.id.unwrap_or(0),
            pr_id
        ));
    }

    Ok(())
}

async fn activity(ctx: Context, pr_id: u64, repo: Option<String>, workspace: Option<String>) -> Result<()> {
    let (ws, r) = ctx.resolve_workspace_repo(workspace.as_deref(), repo.as_deref())?;

    let activity = ctx.client.get_pull_request_activity(&ws, &r, pr_id).await?;

    if ctx.printer.is_json() {
        ctx.printer.print_list(&activity.values)?;
    } else {
        for item in &activity.values {
            if let Some(comment) = &item.comment {
                println!(
                    "Comment by {} ({})",
                    comment.user.as_ref().map(|u| u.name()).unwrap_or_default(),
                    utils::format_time(comment.created_on.as_ref())
                );
            }
            if let Some(approval) = &item.approval {
                println!(
                    "Approved by {} ({})",
                    approval.user.as_ref().map(|u| u.name()).unwrap_or_default(),
                    utils::format_time(approval.date.as_ref())
                );
            }
            if let Some(update) = &item.update {
                println!(
                    "Updated by {} ({})",
                    update.author.as_ref().map(|u| u.name()).unwrap_or_default(),
                    utils::format_time(update.date.as_ref())
                );
            }
        }
    }

    Ok(())
}

async fn checkout(ctx: Context, pr_id: u64, repo: Option<String>, workspace: Option<String>) -> Result<()> {
    let (ws, r) = ctx.resolve_workspace_repo(workspace.as_deref(), repo.as_deref())?;

    let pr = ctx.client.get_pull_request(&ws, &r, pr_id).await?;

    let source_branch = pr
        .source
        .as_ref()
        .and_then(|s| s.branch.as_ref())
        .and_then(|b| b.name.clone())
        .ok_or_else(|| anyhow::anyhow!("Could not find source branch"))?;

    // Fetch and checkout
    ctx.printer.info(&format!("Fetching and checking out branch: {}", source_branch));

    utils::fetch("origin", false)?;
    utils::checkout(&source_branch, false)?;

    ctx.printer.success(&format!("Checked out branch: {}", source_branch));

    Ok(())
}
