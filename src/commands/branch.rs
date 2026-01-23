use anyhow::Result;
use clap::Subcommand;

use crate::models::{BranchTarget, CreateBranch, CreateBranchRestriction, CreateTag};
use crate::output::TableData;
use crate::utils;

use super::Context;

#[derive(Subcommand, Debug)]
pub enum BranchCommands {
    /// List branches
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

    /// View branch details
    View {
        /// Branch name
        branch: String,

        /// Repository slug
        #[arg(short, long)]
        repo: Option<String>,

        /// Workspace slug
        #[arg(short, long)]
        workspace: Option<String>,
    },

    /// Create a new branch
    Create {
        /// Branch name
        name: String,

        /// Source commit or branch
        #[arg(short, long)]
        from: Option<String>,

        /// Repository slug
        #[arg(short, long)]
        repo: Option<String>,

        /// Workspace slug
        #[arg(short, long)]
        workspace: Option<String>,
    },

    /// Delete a branch
    Delete {
        /// Branch name
        branch: String,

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

    /// List tags
    Tags {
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
    },

    /// Create a tag
    CreateTag {
        /// Tag name
        name: String,

        /// Target commit hash
        #[arg(short, long)]
        target: String,

        /// Tag message
        #[arg(short, long)]
        message: Option<String>,

        /// Repository slug
        #[arg(short, long)]
        repo: Option<String>,

        /// Workspace slug
        #[arg(short, long)]
        workspace: Option<String>,
    },

    /// Delete a tag
    DeleteTag {
        /// Tag name
        tag: String,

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

    /// List branch restrictions
    Restrictions {
        /// Repository slug
        #[arg(short, long)]
        repo: Option<String>,

        /// Workspace slug
        #[arg(short, long)]
        workspace: Option<String>,
    },

    /// Add a branch restriction
    Restrict {
        /// Restriction kind (push, force, delete, etc.)
        kind: String,

        /// Branch pattern (e.g., "main", "feature/*")
        #[arg(short, long)]
        pattern: String,

        /// Repository slug
        #[arg(short, long)]
        repo: Option<String>,

        /// Workspace slug
        #[arg(short, long)]
        workspace: Option<String>,

        /// Minimum approvals required
        #[arg(long)]
        value: Option<u32>,
    },

    /// Remove a branch restriction
    Unrestrict {
        /// Restriction ID
        id: u64,

        /// Repository slug
        #[arg(short, long)]
        repo: Option<String>,

        /// Workspace slug
        #[arg(short, long)]
        workspace: Option<String>,
    },

    /// Show branching model
    Model {
        /// Repository slug
        #[arg(short, long)]
        repo: Option<String>,

        /// Workspace slug
        #[arg(short, long)]
        workspace: Option<String>,
    },
}

pub async fn execute(cmd: BranchCommands, ctx: Context) -> Result<()> {
    match cmd {
        BranchCommands::List {
            repo,
            workspace,
            query,
            sort,
            page,
            limit,
        } => list(ctx, repo, workspace, query, sort, page, limit).await,
        BranchCommands::View {
            branch,
            repo,
            workspace,
        } => view(ctx, branch, repo, workspace).await,
        BranchCommands::Create {
            name,
            from,
            repo,
            workspace,
        } => create(ctx, name, from, repo, workspace).await,
        BranchCommands::Delete {
            branch,
            repo,
            workspace,
            yes,
        } => delete(ctx, branch, repo, workspace, yes).await,
        BranchCommands::Tags {
            repo,
            workspace,
            query,
            sort,
        } => tags(ctx, repo, workspace, query, sort).await,
        BranchCommands::CreateTag {
            name,
            target,
            message,
            repo,
            workspace,
        } => create_tag(ctx, name, target, message, repo, workspace).await,
        BranchCommands::DeleteTag {
            tag,
            repo,
            workspace,
            yes,
        } => delete_tag(ctx, tag, repo, workspace, yes).await,
        BranchCommands::Restrictions { repo, workspace } => restrictions(ctx, repo, workspace).await,
        BranchCommands::Restrict {
            kind,
            pattern,
            repo,
            workspace,
            value,
        } => restrict(ctx, kind, pattern, repo, workspace, value).await,
        BranchCommands::Unrestrict {
            id,
            repo,
            workspace,
        } => unrestrict(ctx, id, repo, workspace).await,
        BranchCommands::Model { repo, workspace } => model(ctx, repo, workspace).await,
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
    let branches = ctx
        .client
        .list_branches(&ws, &r, query.as_deref(), sort.as_deref(), page, limit)
        .await?;

    if ctx.printer.is_json() {
        ctx.printer.print_list(&branches.values)?;
    } else {
        let mut table = TableData::new(vec!["Name", "Commit", "Message", "Date"]);

        for branch in &branches.values {
            let commit = branch.target.as_ref();
            table.add_row(vec![
                branch.name.clone().unwrap_or_default(),
                commit.map(|c| c.short_hash()).unwrap_or_default(),
                commit.map(|c| c.subject()).unwrap_or_default(),
                commit
                    .and_then(|c| c.date.as_ref())
                    .map(|d| utils::format_time(Some(d)))
                    .unwrap_or_default(),
            ]);
        }

        ctx.printer.print_table(&table)?;
    }

    Ok(())
}

async fn view(ctx: Context, branch: String, repo: Option<String>, workspace: Option<String>) -> Result<()> {
    let (ws, r) = ctx.resolve_workspace_repo(workspace.as_deref(), repo.as_deref())?;
    let branch_info = ctx.client.get_branch(&ws, &r, &branch).await?;

    if ctx.printer.is_json() {
        ctx.printer.print(&branch_info)?;
    } else {
        println!("Branch: {}", branch_info.name.as_deref().unwrap_or("-"));

        if let Some(commit) = &branch_info.target {
            println!("Latest commit: {}", commit.short_hash());
            println!("Message: {}", commit.subject());
            println!("Date: {}", utils::format_time(commit.date.as_ref()));

            if let Some(author) = &commit.author {
                if let Some(user) = &author.user {
                    println!("Author: {}", user.name());
                }
            }
        }

        if let Some(strategies) = &branch_info.merge_strategies {
            println!("Merge strategies: {}", strategies.join(", "));
        }
        if let Some(default) = &branch_info.default_merge_strategy {
            println!("Default merge strategy: {}", default);
        }
    }

    Ok(())
}

async fn create(
    ctx: Context,
    name: String,
    from: Option<String>,
    repo: Option<String>,
    workspace: Option<String>,
) -> Result<()> {
    let (ws, r) = ctx.resolve_workspace_repo(workspace.as_deref(), repo.as_deref())?;

    // Get source commit hash
    let target_hash = match from {
        Some(ref_name) => {
            // Try to resolve as branch first, then as commit
            match ctx.client.get_branch(&ws, &r, &ref_name).await {
                Ok(branch) => branch
                    .target
                    .and_then(|c| c.hash)
                    .ok_or_else(|| anyhow::anyhow!("Could not get commit hash from branch"))?,
                Err(_) => ref_name, // Assume it's a commit hash
            }
        }
        None => {
            // Use HEAD of main branch
            let repo_info = ctx.client.get_repository(&ws, &r).await?;
            let main_branch = repo_info
                .mainbranch
                .and_then(|b| b.name)
                .unwrap_or_else(|| "main".to_string());

            ctx.client
                .get_branch(&ws, &r, &main_branch)
                .await?
                .target
                .and_then(|c| c.hash)
                .ok_or_else(|| anyhow::anyhow!("Could not get commit hash from main branch"))?
        }
    };

    let request = CreateBranch {
        name: name.clone(),
        target: BranchTarget { hash: target_hash },
    };

    let branch = ctx.client.create_branch(&ws, &r, &request).await?;

    if ctx.printer.is_json() {
        ctx.printer.print(&branch)?;
    } else {
        ctx.printer.success(&format!("Created branch: {}", name));
    }

    Ok(())
}

async fn delete(
    ctx: Context,
    branch: String,
    repo: Option<String>,
    workspace: Option<String>,
    yes: bool,
) -> Result<()> {
    let (ws, r) = ctx.resolve_workspace_repo(workspace.as_deref(), repo.as_deref())?;

    if !yes {
        let confirm: bool = dialoguer::Confirm::new()
            .with_prompt(format!("Are you sure you want to delete branch '{}'?", branch))
            .default(false)
            .interact()?;

        if !confirm {
            ctx.printer.info("Cancelled");
            return Ok(());
        }
    }

    ctx.client.delete_branch(&ws, &r, &branch).await?;
    ctx.printer.success(&format!("Deleted branch: {}", branch));

    Ok(())
}

async fn tags(
    ctx: Context,
    repo: Option<String>,
    workspace: Option<String>,
    query: Option<String>,
    sort: Option<String>,
) -> Result<()> {
    let (ws, r) = ctx.resolve_workspace_repo(workspace.as_deref(), repo.as_deref())?;
    let tags = ctx
        .client
        .list_tags(&ws, &r, query.as_deref(), sort.as_deref())
        .await?;

    if ctx.printer.is_json() {
        ctx.printer.print_list(&tags.values)?;
    } else {
        let mut table = TableData::new(vec!["Name", "Commit", "Message", "Date"]);

        for tag in &tags.values {
            let commit = tag.target.as_ref();
            table.add_row(vec![
                tag.name.clone().unwrap_or_default(),
                commit.map(|c| c.short_hash()).unwrap_or_default(),
                tag.message
                    .clone()
                    .or_else(|| commit.map(|c| c.subject()))
                    .unwrap_or_default(),
                tag.date
                    .as_ref()
                    .map(|d| utils::format_time(Some(d)))
                    .or_else(|| commit.and_then(|c| c.date.as_ref()).map(|d| utils::format_time(Some(d))))
                    .unwrap_or_default(),
            ]);
        }

        ctx.printer.print_table(&table)?;
    }

    Ok(())
}

async fn create_tag(
    ctx: Context,
    name: String,
    target: String,
    message: Option<String>,
    repo: Option<String>,
    workspace: Option<String>,
) -> Result<()> {
    let (ws, r) = ctx.resolve_workspace_repo(workspace.as_deref(), repo.as_deref())?;

    let request = CreateTag {
        name: name.clone(),
        target: BranchTarget { hash: target },
        message,
    };

    let tag = ctx.client.create_tag(&ws, &r, &request).await?;

    if ctx.printer.is_json() {
        ctx.printer.print(&tag)?;
    } else {
        ctx.printer.success(&format!("Created tag: {}", name));
    }

    Ok(())
}

async fn delete_tag(
    ctx: Context,
    tag: String,
    repo: Option<String>,
    workspace: Option<String>,
    yes: bool,
) -> Result<()> {
    let (ws, r) = ctx.resolve_workspace_repo(workspace.as_deref(), repo.as_deref())?;

    if !yes {
        let confirm: bool = dialoguer::Confirm::new()
            .with_prompt(format!("Are you sure you want to delete tag '{}'?", tag))
            .default(false)
            .interact()?;

        if !confirm {
            ctx.printer.info("Cancelled");
            return Ok(());
        }
    }

    ctx.client.delete_tag(&ws, &r, &tag).await?;
    ctx.printer.success(&format!("Deleted tag: {}", tag));

    Ok(())
}

async fn restrictions(ctx: Context, repo: Option<String>, workspace: Option<String>) -> Result<()> {
    let (ws, r) = ctx.resolve_workspace_repo(workspace.as_deref(), repo.as_deref())?;
    let restrictions = ctx.client.list_branch_restrictions(&ws, &r).await?;

    if ctx.printer.is_json() {
        ctx.printer.print_list(&restrictions.values)?;
    } else {
        let mut table = TableData::new(vec!["ID", "Kind", "Pattern", "Value"]);

        for restriction in &restrictions.values {
            table.add_row(vec![
                restriction.id.map(|id| id.to_string()).unwrap_or_default(),
                restriction.kind.clone().unwrap_or_default(),
                restriction.pattern.clone().unwrap_or_default(),
                restriction.value.map(|v| v.to_string()).unwrap_or_default(),
            ]);
        }

        ctx.printer.print_table(&table)?;
    }

    Ok(())
}

async fn restrict(
    ctx: Context,
    kind: String,
    pattern: String,
    repo: Option<String>,
    workspace: Option<String>,
    value: Option<u32>,
) -> Result<()> {
    let (ws, r) = ctx.resolve_workspace_repo(workspace.as_deref(), repo.as_deref())?;

    let request = CreateBranchRestriction {
        kind,
        branch_match_kind: Some("glob".to_string()),
        branch_type: None,
        pattern: Some(pattern.clone()),
        users: None,
        groups: None,
        value,
    };

    let restriction = ctx.client.create_branch_restriction(&ws, &r, &request).await?;

    if ctx.printer.is_json() {
        ctx.printer.print(&restriction)?;
    } else {
        ctx.printer.success(&format!(
            "Created branch restriction #{} for pattern: {}",
            restriction.id.unwrap_or(0),
            pattern
        ));
    }

    Ok(())
}

async fn unrestrict(ctx: Context, id: u64, repo: Option<String>, workspace: Option<String>) -> Result<()> {
    let (ws, r) = ctx.resolve_workspace_repo(workspace.as_deref(), repo.as_deref())?;

    ctx.client.delete_branch_restriction(&ws, &r, id).await?;
    ctx.printer.success(&format!("Deleted branch restriction #{}", id));

    Ok(())
}

async fn model(ctx: Context, repo: Option<String>, workspace: Option<String>) -> Result<()> {
    let (ws, r) = ctx.resolve_workspace_repo(workspace.as_deref(), repo.as_deref())?;
    let model = ctx.client.get_branching_model(&ws, &r).await?;

    if ctx.printer.is_json() {
        ctx.printer.print(&model)?;
    } else {
        println!("Branching Model");
        println!("===============\n");

        if let Some(dev) = &model.development {
            println!(
                "Development branch: {}",
                dev.branch.as_ref().and_then(|b| b.name.clone()).unwrap_or_default()
            );
        }
        if let Some(prod) = &model.production {
            println!(
                "Production branch: {}",
                prod.branch
                    .as_ref()
                    .and_then(|b| b.name.clone())
                    .unwrap_or_default()
            );
        }

        if let Some(types) = &model.branch_types {
            println!("\nBranch Types:");
            for bt in types {
                let enabled = if bt.enabled.unwrap_or(false) {
                    "enabled"
                } else {
                    "disabled"
                };
                println!(
                    "  {}: prefix='{}' ({})",
                    bt.kind.as_deref().unwrap_or("-"),
                    bt.prefix.as_deref().unwrap_or("-"),
                    enabled
                );
            }
        }
    }

    Ok(())
}
