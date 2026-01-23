use anyhow::Result;
use clap::Subcommand;

use crate::models::{Content, CreateIssue, CreateIssueComment, IssueUserRef, UpdateIssue};
use crate::output::TableData;
use crate::utils;

use super::Context;

#[derive(Subcommand, Debug)]
pub enum IssueCommands {
    /// List issues
    List {
        /// Repository slug
        #[arg(short, long)]
        repo: Option<String>,

        /// Workspace slug
        #[arg(short, long)]
        workspace: Option<String>,

        /// Filter query
        #[arg(short = 'Q', long)]
        query: Option<String>,

        /// Sort by field
        #[arg(short, long)]
        sort: Option<String>,

        /// Page number
        #[arg(long)]
        page: Option<u32>,

        /// Items per page
        #[arg(long)]
        limit: Option<u32>,
    },

    /// View an issue
    View {
        /// Issue ID
        issue_id: u64,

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

    /// Create an issue
    Create {
        /// Issue title
        #[arg(short, long)]
        title: String,

        /// Issue body/content
        #[arg(short, long)]
        body: Option<String>,

        /// Issue kind (bug, enhancement, proposal, task)
        #[arg(short, long)]
        kind: Option<String>,

        /// Issue priority (trivial, minor, major, critical, blocker)
        #[arg(short, long)]
        priority: Option<String>,

        /// Assignee UUID
        #[arg(short, long)]
        assignee: Option<String>,

        /// Repository slug
        #[arg(short, long)]
        repo: Option<String>,

        /// Workspace slug
        #[arg(short, long)]
        workspace: Option<String>,
    },

    /// Update an issue
    Edit {
        /// Issue ID
        issue_id: u64,

        /// New title
        #[arg(short, long)]
        title: Option<String>,

        /// New body/content
        #[arg(short, long)]
        body: Option<String>,

        /// New state (new, open, resolved, on hold, invalid, duplicate, wontfix, closed)
        #[arg(short, long)]
        state: Option<String>,

        /// New kind
        #[arg(short, long)]
        kind: Option<String>,

        /// New priority
        #[arg(short, long)]
        priority: Option<String>,

        /// New assignee UUID
        #[arg(short, long)]
        assignee: Option<String>,

        /// Repository slug
        #[arg(short, long)]
        repo: Option<String>,

        /// Workspace slug
        #[arg(short, long)]
        workspace: Option<String>,
    },

    /// Close an issue
    Close {
        /// Issue ID
        issue_id: u64,

        /// Repository slug
        #[arg(short, long)]
        repo: Option<String>,

        /// Workspace slug
        #[arg(short, long)]
        workspace: Option<String>,
    },

    /// Reopen an issue
    Reopen {
        /// Issue ID
        issue_id: u64,

        /// Repository slug
        #[arg(short, long)]
        repo: Option<String>,

        /// Workspace slug
        #[arg(short, long)]
        workspace: Option<String>,
    },

    /// Delete an issue
    Delete {
        /// Issue ID
        issue_id: u64,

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

    /// List issue comments
    Comments {
        /// Issue ID
        issue_id: u64,

        /// Repository slug
        #[arg(short, long)]
        repo: Option<String>,

        /// Workspace slug
        #[arg(short, long)]
        workspace: Option<String>,
    },

    /// Add a comment to an issue
    Comment {
        /// Issue ID
        issue_id: u64,

        /// Comment body
        #[arg(short, long)]
        body: String,

        /// Repository slug
        #[arg(short, long)]
        repo: Option<String>,

        /// Workspace slug
        #[arg(short, long)]
        workspace: Option<String>,
    },
}

pub async fn execute(cmd: IssueCommands, ctx: Context) -> Result<()> {
    match cmd {
        IssueCommands::List {
            repo,
            workspace,
            query,
            sort,
            page,
            limit,
        } => list(ctx, repo, workspace, query, sort, page, limit).await,
        IssueCommands::View {
            issue_id,
            repo,
            workspace,
            web,
        } => view(ctx, issue_id, repo, workspace, web).await,
        IssueCommands::Create {
            title,
            body,
            kind,
            priority,
            assignee,
            repo,
            workspace,
        } => create(ctx, title, body, kind, priority, assignee, repo, workspace).await,
        IssueCommands::Edit {
            issue_id,
            title,
            body,
            state,
            kind,
            priority,
            assignee,
            repo,
            workspace,
        } => edit(ctx, issue_id, title, body, state, kind, priority, assignee, repo, workspace).await,
        IssueCommands::Close {
            issue_id,
            repo,
            workspace,
        } => close(ctx, issue_id, repo, workspace).await,
        IssueCommands::Reopen {
            issue_id,
            repo,
            workspace,
        } => reopen(ctx, issue_id, repo, workspace).await,
        IssueCommands::Delete {
            issue_id,
            repo,
            workspace,
            yes,
        } => delete(ctx, issue_id, repo, workspace, yes).await,
        IssueCommands::Comments {
            issue_id,
            repo,
            workspace,
        } => comments(ctx, issue_id, repo, workspace).await,
        IssueCommands::Comment {
            issue_id,
            body,
            repo,
            workspace,
        } => comment(ctx, issue_id, body, repo, workspace).await,
    }
}

async fn list(
    ctx: Context,
    repo: Option<String>,
    workspace: Option<String>,
    query: Option<String>,
    sort: Option<String>,
    page: Option<u32>,
    limit: Option<u32>,
) -> Result<()> {
    let (ws, r) = ctx.resolve_workspace_repo(workspace.as_deref(), repo.as_deref())?;
    let issues = ctx
        .client
        .list_issues(&ws, &r, query.as_deref(), sort.as_deref(), page, limit)
        .await?;

    if ctx.printer.is_json() {
        ctx.printer.print_list(&issues.values)?;
    } else {
        let mut table = TableData::new(vec!["ID", "Title", "State", "Kind", "Priority", "Updated"]);

        for issue in &issues.values {
            table.add_row(vec![
                issue.id.map(|id| format!("#{}", id)).unwrap_or_default(),
                issue.title.clone().unwrap_or_default(),
                issue.state_str(),
                issue
                    .kind
                    .as_ref()
                    .map(|k| k.to_string())
                    .unwrap_or_default(),
                issue
                    .priority
                    .as_ref()
                    .map(|p| p.to_string())
                    .unwrap_or_default(),
                utils::format_time(issue.updated_on.as_ref()),
            ]);
        }

        ctx.printer.print_table(&table)?;
    }

    Ok(())
}

async fn view(
    ctx: Context,
    issue_id: u64,
    repo: Option<String>,
    workspace: Option<String>,
    web: bool,
) -> Result<()> {
    let (ws, r) = ctx.resolve_workspace_repo(workspace.as_deref(), repo.as_deref())?;
    let issue = ctx.client.get_issue(&ws, &r, issue_id).await?;

    if web {
        if let Some(links) = &issue.links {
            if let Some(html) = &links.html {
                open::that(&html.href)?;
                ctx.printer.success(&format!("Opened issue #{} in browser", issue_id));
                return Ok(());
            }
        }
        anyhow::bail!("Could not find issue URL");
    }

    if ctx.printer.is_json() {
        ctx.printer.print(&issue)?;
    } else {
        println!("Issue #{}: {}", issue.number(), issue.title.as_deref().unwrap_or("-"));
        println!("State: {}", issue.state_str());
        println!(
            "Kind: {}",
            issue.kind.as_ref().map(|k| k.to_string()).unwrap_or_default()
        );
        println!(
            "Priority: {}",
            issue
                .priority
                .as_ref()
                .map(|p| p.to_string())
                .unwrap_or_default()
        );
        println!(
            "Reporter: {}",
            issue.reporter.as_ref().map(|u| u.name()).unwrap_or_default()
        );
        println!(
            "Assignee: {}",
            issue
                .assignee
                .as_ref()
                .map(|u| u.name())
                .unwrap_or_else(|| "Unassigned".to_string())
        );
        println!("Votes: {}", issue.votes.unwrap_or(0));
        println!("Created: {}", utils::format_time(issue.created_on.as_ref()));
        println!("Updated: {}", utils::format_time(issue.updated_on.as_ref()));

        if let Some(content) = &issue.content {
            if let Some(raw) = &content.raw {
                println!("\nDescription:\n{}", raw);
            }
        }

        if let Some(links) = &issue.links {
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
    body: Option<String>,
    kind: Option<String>,
    priority: Option<String>,
    assignee: Option<String>,
    repo: Option<String>,
    workspace: Option<String>,
) -> Result<()> {
    let (ws, r) = ctx.resolve_workspace_repo(workspace.as_deref(), repo.as_deref())?;

    let request = CreateIssue {
        title,
        content: body.map(|b| Content {
            raw: Some(b),
            markup: Some("markdown".to_string()),
            html: None,
        }),
        kind,
        priority,
        assignee: assignee.map(|uuid| IssueUserRef { uuid }),
        component: None,
        milestone: None,
        version: None,
    };

    let issue = ctx.client.create_issue(&ws, &r, &request).await?;

    if ctx.printer.is_json() {
        ctx.printer.print(&issue)?;
    } else {
        ctx.printer.success(&format!(
            "Created issue #{}: {}",
            issue.number(),
            issue.title.as_deref().unwrap_or("-")
        ));
    }

    Ok(())
}

async fn edit(
    ctx: Context,
    issue_id: u64,
    title: Option<String>,
    body: Option<String>,
    state: Option<String>,
    kind: Option<String>,
    priority: Option<String>,
    assignee: Option<String>,
    repo: Option<String>,
    workspace: Option<String>,
) -> Result<()> {
    let (ws, r) = ctx.resolve_workspace_repo(workspace.as_deref(), repo.as_deref())?;

    let request = UpdateIssue {
        title,
        content: body.map(|b| Content {
            raw: Some(b),
            markup: Some("markdown".to_string()),
            html: None,
        }),
        state,
        kind,
        priority,
        assignee: assignee.map(|uuid| IssueUserRef { uuid }),
        component: None,
        milestone: None,
        version: None,
    };

    let issue = ctx.client.update_issue(&ws, &r, issue_id, &request).await?;

    if ctx.printer.is_json() {
        ctx.printer.print(&issue)?;
    } else {
        ctx.printer.success(&format!("Updated issue #{}", issue_id));
    }

    Ok(())
}

async fn close(ctx: Context, issue_id: u64, repo: Option<String>, workspace: Option<String>) -> Result<()> {
    let (ws, r) = ctx.resolve_workspace_repo(workspace.as_deref(), repo.as_deref())?;

    let request = UpdateIssue {
        state: Some("closed".to_string()),
        ..Default::default()
    };

    let issue = ctx.client.update_issue(&ws, &r, issue_id, &request).await?;

    if ctx.printer.is_json() {
        ctx.printer.print(&issue)?;
    } else {
        ctx.printer.success(&format!("Closed issue #{}", issue_id));
    }

    Ok(())
}

async fn reopen(ctx: Context, issue_id: u64, repo: Option<String>, workspace: Option<String>) -> Result<()> {
    let (ws, r) = ctx.resolve_workspace_repo(workspace.as_deref(), repo.as_deref())?;

    let request = UpdateIssue {
        state: Some("open".to_string()),
        ..Default::default()
    };

    let issue = ctx.client.update_issue(&ws, &r, issue_id, &request).await?;

    if ctx.printer.is_json() {
        ctx.printer.print(&issue)?;
    } else {
        ctx.printer.success(&format!("Reopened issue #{}", issue_id));
    }

    Ok(())
}

async fn delete(
    ctx: Context,
    issue_id: u64,
    repo: Option<String>,
    workspace: Option<String>,
    yes: bool,
) -> Result<()> {
    let (ws, r) = ctx.resolve_workspace_repo(workspace.as_deref(), repo.as_deref())?;

    if !yes {
        let confirm: bool = dialoguer::Confirm::new()
            .with_prompt(format!("Are you sure you want to delete issue #{}?", issue_id))
            .default(false)
            .interact()?;

        if !confirm {
            ctx.printer.info("Cancelled");
            return Ok(());
        }
    }

    ctx.client.delete_issue(&ws, &r, issue_id).await?;
    ctx.printer.success(&format!("Deleted issue #{}", issue_id));

    Ok(())
}

async fn comments(ctx: Context, issue_id: u64, repo: Option<String>, workspace: Option<String>) -> Result<()> {
    let (ws, r) = ctx.resolve_workspace_repo(workspace.as_deref(), repo.as_deref())?;
    let comments = ctx.client.list_issue_comments(&ws, &r, issue_id).await?;

    if ctx.printer.is_json() {
        ctx.printer.print_list(&comments.values)?;
    } else {
        for comment in &comments.values {
            println!(
                "--- Comment #{} by {} ({})",
                comment.id.unwrap_or(0),
                comment.user.as_ref().map(|u| u.name()).unwrap_or_default(),
                utils::format_time(comment.created_on.as_ref())
            );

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
    issue_id: u64,
    body: String,
    repo: Option<String>,
    workspace: Option<String>,
) -> Result<()> {
    let (ws, r) = ctx.resolve_workspace_repo(workspace.as_deref(), repo.as_deref())?;

    let request = CreateIssueComment {
        content: Content {
            raw: Some(body),
            markup: Some("markdown".to_string()),
            html: None,
        },
    };

    let comment = ctx
        .client
        .create_issue_comment(&ws, &r, issue_id, &request)
        .await?;

    if ctx.printer.is_json() {
        ctx.printer.print(&comment)?;
    } else {
        ctx.printer.success(&format!(
            "Added comment #{} to issue #{}",
            comment.id.unwrap_or(0),
            issue_id
        ));
    }

    Ok(())
}
