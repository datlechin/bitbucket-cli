use anyhow::Result;
use clap::Subcommand;

use crate::models::{CreateWebhook, UpdateWebhook};
use crate::output::TableData;
use crate::utils;

use super::Context;

#[derive(Subcommand, Debug)]
pub enum WebhookCommands {
    /// List webhooks
    List {
        /// Repository slug
        #[arg(short, long)]
        repo: Option<String>,

        /// Workspace slug
        #[arg(short, long)]
        workspace: Option<String>,
    },

    /// View a webhook
    View {
        /// Webhook UUID
        uuid: String,

        /// Repository slug
        #[arg(short, long)]
        repo: Option<String>,

        /// Workspace slug
        #[arg(short, long)]
        workspace: Option<String>,
    },

    /// Create a webhook
    Create {
        /// Webhook URL
        #[arg(short, long)]
        url: String,

        /// Webhook description
        #[arg(short, long)]
        description: String,

        /// Events to subscribe to (comma-separated)
        #[arg(short, long)]
        events: String,

        /// Webhook secret for signature verification
        #[arg(long)]
        secret: Option<String>,

        /// Create as inactive
        #[arg(long)]
        inactive: bool,

        /// Repository slug
        #[arg(short, long)]
        repo: Option<String>,

        /// Workspace slug
        #[arg(short, long)]
        workspace: Option<String>,
    },

    /// Update a webhook
    Edit {
        /// Webhook UUID
        uuid: String,

        /// New URL
        #[arg(short, long)]
        url: Option<String>,

        /// New description
        #[arg(short, long)]
        description: Option<String>,

        /// New events (comma-separated)
        #[arg(short, long)]
        events: Option<String>,

        /// New secret
        #[arg(long)]
        secret: Option<String>,

        /// Activate webhook
        #[arg(long)]
        activate: bool,

        /// Deactivate webhook
        #[arg(long)]
        deactivate: bool,

        /// Repository slug
        #[arg(short, long)]
        repo: Option<String>,

        /// Workspace slug
        #[arg(short, long)]
        workspace: Option<String>,
    },

    /// Delete a webhook
    Delete {
        /// Webhook UUID
        uuid: String,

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

    /// List available webhook events
    Events,
}

pub async fn execute(cmd: WebhookCommands, ctx: Context) -> Result<()> {
    match cmd {
        WebhookCommands::List { repo, workspace } => list(ctx, repo, workspace).await,
        WebhookCommands::View {
            uuid,
            repo,
            workspace,
        } => view(ctx, uuid, repo, workspace).await,
        WebhookCommands::Create {
            url,
            description,
            events,
            secret,
            inactive,
            repo,
            workspace,
        } => create(ctx, url, description, events, secret, inactive, repo, workspace).await,
        WebhookCommands::Edit {
            uuid,
            url,
            description,
            events,
            secret,
            activate,
            deactivate,
            repo,
            workspace,
        } => edit(ctx, uuid, url, description, events, secret, activate, deactivate, repo, workspace).await,
        WebhookCommands::Delete {
            uuid,
            repo,
            workspace,
            yes,
        } => delete(ctx, uuid, repo, workspace, yes).await,
        WebhookCommands::Events => list_events(ctx).await,
    }
}

async fn list(ctx: Context, repo: Option<String>, workspace: Option<String>) -> Result<()> {
    let (ws, r) = ctx.resolve_workspace_repo(workspace.as_deref(), repo.as_deref())?;
    let webhooks = ctx.client.list_webhooks(&ws, &r).await?;

    if ctx.printer.is_json() {
        ctx.printer.print_list(&webhooks.values)?;
    } else {
        let mut table = TableData::new(vec!["UUID", "Description", "URL", "Active", "Events"]);

        for webhook in &webhooks.values {
            table.add_row(vec![
                webhook.uuid.clone().unwrap_or_default(),
                webhook.description.clone().unwrap_or_default(),
                webhook.url.clone().unwrap_or_default(),
                if webhook.active.unwrap_or(false) {
                    "Yes"
                } else {
                    "No"
                }
                .to_string(),
                webhook
                    .events
                    .as_ref()
                    .map(|e| e.join(", "))
                    .unwrap_or_default(),
            ]);
        }

        ctx.printer.print_table(&table)?;
    }

    Ok(())
}

async fn view(ctx: Context, uuid: String, repo: Option<String>, workspace: Option<String>) -> Result<()> {
    let (ws, r) = ctx.resolve_workspace_repo(workspace.as_deref(), repo.as_deref())?;

    let webhook_uuid = if uuid.starts_with('{') {
        uuid
    } else {
        format!("{{{}}}", uuid)
    };

    let webhook = ctx.client.get_webhook(&ws, &r, &webhook_uuid).await?;

    if ctx.printer.is_json() {
        ctx.printer.print(&webhook)?;
    } else {
        println!("UUID: {}", webhook.uuid.as_deref().unwrap_or("-"));
        println!("Description: {}", webhook.description.as_deref().unwrap_or("-"));
        println!("URL: {}", webhook.url.as_deref().unwrap_or("-"));
        println!(
            "Active: {}",
            if webhook.active.unwrap_or(false) {
                "Yes"
            } else {
                "No"
            }
        );
        println!(
            "Secret set: {}",
            if webhook.secret_set.unwrap_or(false) {
                "Yes"
            } else {
                "No"
            }
        );
        println!("Created: {}", utils::format_time(webhook.created_at.as_ref()));

        if let Some(events) = &webhook.events {
            println!("\nEvents:");
            for event in events {
                println!("  - {}", event);
            }
        }
    }

    Ok(())
}

async fn create(
    ctx: Context,
    url: String,
    description: String,
    events: String,
    secret: Option<String>,
    inactive: bool,
    repo: Option<String>,
    workspace: Option<String>,
) -> Result<()> {
    let (ws, r) = ctx.resolve_workspace_repo(workspace.as_deref(), repo.as_deref())?;

    let event_list: Vec<String> = events.split(',').map(|s| s.trim().to_string()).collect();

    let request = CreateWebhook {
        url,
        description: description.clone(),
        active: !inactive,
        events: event_list,
        secret,
    };

    let webhook = ctx.client.create_webhook(&ws, &r, &request).await?;

    if ctx.printer.is_json() {
        ctx.printer.print(&webhook)?;
    } else {
        ctx.printer.success(&format!(
            "Created webhook: {} ({})",
            description,
            webhook.uuid.as_deref().unwrap_or("-")
        ));
    }

    Ok(())
}

async fn edit(
    ctx: Context,
    uuid: String,
    url: Option<String>,
    description: Option<String>,
    events: Option<String>,
    secret: Option<String>,
    activate: bool,
    deactivate: bool,
    repo: Option<String>,
    workspace: Option<String>,
) -> Result<()> {
    let (ws, r) = ctx.resolve_workspace_repo(workspace.as_deref(), repo.as_deref())?;

    let webhook_uuid = if uuid.starts_with('{') {
        uuid.clone()
    } else {
        format!("{{{}}}", uuid)
    };

    let active = if activate {
        Some(true)
    } else if deactivate {
        Some(false)
    } else {
        None
    };

    let request = UpdateWebhook {
        url,
        description,
        active,
        events: events.map(|e| e.split(',').map(|s| s.trim().to_string()).collect()),
        secret,
    };

    let webhook = ctx.client.update_webhook(&ws, &r, &webhook_uuid, &request).await?;

    if ctx.printer.is_json() {
        ctx.printer.print(&webhook)?;
    } else {
        ctx.printer.success(&format!("Updated webhook: {}", uuid));
    }

    Ok(())
}

async fn delete(
    ctx: Context,
    uuid: String,
    repo: Option<String>,
    workspace: Option<String>,
    yes: bool,
) -> Result<()> {
    let (ws, r) = ctx.resolve_workspace_repo(workspace.as_deref(), repo.as_deref())?;

    if !yes {
        let confirm: bool = dialoguer::Confirm::new()
            .with_prompt(format!("Are you sure you want to delete webhook '{}'?", uuid))
            .default(false)
            .interact()?;

        if !confirm {
            ctx.printer.info("Cancelled");
            return Ok(());
        }
    }

    let webhook_uuid = if uuid.starts_with('{') {
        uuid.clone()
    } else {
        format!("{{{}}}", uuid)
    };

    ctx.client.delete_webhook(&ws, &r, &webhook_uuid).await?;
    ctx.printer.success(&format!("Deleted webhook: {}", uuid));

    Ok(())
}

async fn list_events(ctx: Context) -> Result<()> {
    // Common webhook events
    let events = vec![
        ("repo:push", "Triggered when code is pushed to a repository"),
        ("repo:fork", "Triggered when a repository is forked"),
        ("repo:commit_status_created", "Triggered when a build status is created"),
        ("repo:commit_status_updated", "Triggered when a build status is updated"),
        ("repo:commit_comment_created", "Triggered when a commit comment is created"),
        ("pullrequest:created", "Triggered when a pull request is created"),
        ("pullrequest:updated", "Triggered when a pull request is updated"),
        ("pullrequest:approved", "Triggered when a pull request is approved"),
        ("pullrequest:unapproved", "Triggered when approval is removed from a pull request"),
        ("pullrequest:fulfilled", "Triggered when a pull request is merged"),
        ("pullrequest:rejected", "Triggered when a pull request is declined"),
        ("pullrequest:comment_created", "Triggered when a comment is added to a pull request"),
        ("pullrequest:comment_updated", "Triggered when a pull request comment is updated"),
        ("pullrequest:comment_deleted", "Triggered when a pull request comment is deleted"),
        ("issue:created", "Triggered when an issue is created"),
        ("issue:updated", "Triggered when an issue is updated"),
        ("issue:comment_created", "Triggered when an issue comment is created"),
    ];

    if ctx.printer.is_json() {
        let json_events: Vec<_> = events
            .iter()
            .map(|(event, desc)| {
                serde_json::json!({
                    "event": event,
                    "description": desc
                })
            })
            .collect();
        ctx.printer.print(&json_events)?;
    } else {
        let mut table = TableData::new(vec!["Event", "Description"]);

        for (event, desc) in events {
            table.add_row(vec![event.to_string(), desc.to_string()]);
        }

        ctx.printer.print_table(&table)?;
    }

    Ok(())
}
