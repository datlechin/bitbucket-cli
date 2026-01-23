use anyhow::Result;
use clap::Subcommand;

use crate::models::{CreateProject, UpdateProject};
use crate::output::TableData;
use crate::utils;

use super::Context;

#[derive(Subcommand, Debug)]
pub enum WorkspaceCommands {
    /// List workspaces
    List {
        /// Page number
        #[arg(long)]
        page: Option<u32>,

        /// Items per page
        #[arg(long)]
        limit: Option<u32>,
    },

    /// View workspace details
    View {
        /// Workspace slug
        workspace: Option<String>,
    },

    /// List workspace members
    Members {
        /// Workspace slug
        #[arg(short, long)]
        workspace: Option<String>,
    },

    /// Search code in workspace
    Search {
        /// Search query
        query: String,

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
}

#[derive(Subcommand, Debug)]
pub enum ProjectCommands {
    /// List projects in a workspace
    List {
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

    /// View project details
    View {
        /// Project key
        key: String,

        /// Workspace slug
        #[arg(short, long)]
        workspace: Option<String>,
    },

    /// Create a project
    Create {
        /// Project name
        name: String,

        /// Project key
        #[arg(short, long)]
        key: String,

        /// Project description
        #[arg(short, long)]
        description: Option<String>,

        /// Make project private
        #[arg(long)]
        private: bool,

        /// Workspace slug
        #[arg(short, long)]
        workspace: Option<String>,
    },

    /// Update a project
    Edit {
        /// Project key
        key: String,

        /// New name
        #[arg(short, long)]
        name: Option<String>,

        /// New description
        #[arg(short, long)]
        description: Option<String>,

        /// Workspace slug
        #[arg(short, long)]
        workspace: Option<String>,
    },

    /// Delete a project
    Delete {
        /// Project key
        key: String,

        /// Workspace slug
        #[arg(short, long)]
        workspace: Option<String>,

        /// Skip confirmation
        #[arg(short, long)]
        yes: bool,
    },
}

pub async fn execute_workspace(cmd: WorkspaceCommands, ctx: Context) -> Result<()> {
    match cmd {
        WorkspaceCommands::List { page, limit } => list_workspaces(ctx, page, limit).await,
        WorkspaceCommands::View { workspace } => view_workspace(ctx, workspace).await,
        WorkspaceCommands::Members { workspace } => list_members(ctx, workspace).await,
        WorkspaceCommands::Search {
            query,
            workspace,
            page,
            limit,
        } => search(ctx, query, workspace, page, limit).await,
    }
}

pub async fn execute_project(cmd: ProjectCommands, ctx: Context) -> Result<()> {
    match cmd {
        ProjectCommands::List {
            workspace,
            page,
            limit,
        } => list_projects(ctx, workspace, page, limit).await,
        ProjectCommands::View { key, workspace } => view_project(ctx, key, workspace).await,
        ProjectCommands::Create {
            name,
            key,
            description,
            private,
            workspace,
        } => create_project(ctx, name, key, description, private, workspace).await,
        ProjectCommands::Edit {
            key,
            name,
            description,
            workspace,
        } => edit_project(ctx, key, name, description, workspace).await,
        ProjectCommands::Delete {
            key,
            workspace,
            yes,
        } => delete_project(ctx, key, workspace, yes).await,
    }
}

async fn list_workspaces(ctx: Context, page: Option<u32>, limit: Option<u32>) -> Result<()> {
    let workspaces = ctx.client.list_workspaces(page, limit).await?;

    if ctx.printer.is_json() {
        ctx.printer.print_list(&workspaces.values)?;
    } else {
        let mut table = TableData::new(vec!["Name", "Slug", "Created"]);

        for ws in &workspaces.values {
            table.add_row(vec![
                ws.name.clone().unwrap_or_default(),
                ws.slug.clone().unwrap_or_default(),
                utils::format_time(ws.created_on.as_ref()),
            ]);
        }

        ctx.printer.print_table(&table)?;
    }

    Ok(())
}

async fn view_workspace(ctx: Context, workspace: Option<String>) -> Result<()> {
    let ws = ctx.resolve_workspace(workspace.as_deref())?;
    let workspace_info = ctx.client.get_workspace(&ws).await?;

    if ctx.printer.is_json() {
        ctx.printer.print(&workspace_info)?;
    } else {
        println!("Workspace: {}", workspace_info.name.as_deref().unwrap_or("-"));
        println!("Slug: {}", workspace_info.slug.as_deref().unwrap_or("-"));
        println!("UUID: {}", workspace_info.uuid.as_deref().unwrap_or("-"));
        println!("Created: {}", utils::format_time(workspace_info.created_on.as_ref()));

        if let Some(links) = &workspace_info.links {
            if let Some(html) = &links.html {
                println!("\nURL: {}", html.href);
            }
        }
    }

    Ok(())
}

async fn list_members(ctx: Context, workspace: Option<String>) -> Result<()> {
    let ws = ctx.resolve_workspace(workspace.as_deref())?;
    let members = ctx.client.list_workspace_members(&ws).await?;

    if ctx.printer.is_json() {
        ctx.printer.print_list(&members.values)?;
    } else {
        let mut table = TableData::new(vec!["Name", "Username", "UUID"]);

        for member in &members.values {
            if let Some(user) = &member.user {
                table.add_row(vec![
                    user.name(),
                    user.username.clone().unwrap_or_default(),
                    user.uuid.clone().unwrap_or_default(),
                ]);
            }
        }

        ctx.printer.print_table(&table)?;
    }

    Ok(())
}

async fn search(
    ctx: Context,
    query: String,
    workspace: Option<String>,
    page: Option<u32>,
    limit: Option<u32>,
) -> Result<()> {
    let ws = ctx.resolve_workspace(workspace.as_deref())?;
    let results = ctx.client.search_code(&ws, &query, page, limit).await?;

    if ctx.printer.is_json() {
        ctx.printer.print(&results)?;
    } else {
        if let Some(values) = &results.values {
            for result in values {
                if let Some(file) = &result.file {
                    println!("File: {}", file.path.as_deref().unwrap_or("-"));
                }

                if let Some(matches) = &result.content_matches {
                    for content_match in matches {
                        if let Some(lines) = &content_match.lines {
                            for line in lines {
                                if let Some(line_num) = line.line {
                                    print!("  Line {}: ", line_num);
                                }
                                if let Some(segments) = &line.segments {
                                    for segment in segments {
                                        print!("{}", segment.text.as_deref().unwrap_or(""));
                                    }
                                    println!();
                                }
                            }
                        }
                    }
                }
                println!();
            }
        }

        if let Some(size) = results.size {
            ctx.printer.info(&format!("Found {} results", size));
        }
    }

    Ok(())
}

async fn list_projects(ctx: Context, workspace: Option<String>, page: Option<u32>, limit: Option<u32>) -> Result<()> {
    let ws = ctx.resolve_workspace(workspace.as_deref())?;
    let projects = ctx.client.list_projects(&ws, page, limit).await?;

    if ctx.printer.is_json() {
        ctx.printer.print_list(&projects.values)?;
    } else {
        let mut table = TableData::new(vec!["Key", "Name", "Description", "Updated"]);

        for project in &projects.values {
            table.add_row(vec![
                project.key.clone().unwrap_or_default(),
                project.name.clone().unwrap_or_default(),
                project
                    .description
                    .clone()
                    .unwrap_or_default()
                    .chars()
                    .take(50)
                    .collect(),
                utils::format_time(project.updated_on.as_ref()),
            ]);
        }

        ctx.printer.print_table(&table)?;
    }

    Ok(())
}

async fn view_project(ctx: Context, key: String, workspace: Option<String>) -> Result<()> {
    let ws = ctx.resolve_workspace(workspace.as_deref())?;
    let project = ctx.client.get_project(&ws, &key).await?;

    if ctx.printer.is_json() {
        ctx.printer.print(&project)?;
    } else {
        println!("Project: {}", project.name.as_deref().unwrap_or("-"));
        println!("Key: {}", project.key.as_deref().unwrap_or("-"));
        println!("UUID: {}", project.uuid.as_deref().unwrap_or("-"));
        println!(
            "Private: {}",
            if project.is_private.unwrap_or(false) {
                "Yes"
            } else {
                "No"
            }
        );
        println!("Created: {}", utils::format_time(project.created_on.as_ref()));
        println!("Updated: {}", utils::format_time(project.updated_on.as_ref()));

        if let Some(desc) = &project.description {
            println!("\nDescription:\n{}", desc);
        }

        if let Some(links) = &project.links {
            if let Some(html) = &links.html {
                println!("\nURL: {}", html.href);
            }
        }
    }

    Ok(())
}

async fn create_project(
    ctx: Context,
    name: String,
    key: String,
    description: Option<String>,
    private: bool,
    workspace: Option<String>,
) -> Result<()> {
    let ws = ctx.resolve_workspace(workspace.as_deref())?;

    let request = CreateProject {
        name: name.clone(),
        key: key.clone(),
        description,
        is_private: Some(private),
    };

    let project = ctx.client.create_project(&ws, &request).await?;

    if ctx.printer.is_json() {
        ctx.printer.print(&project)?;
    } else {
        ctx.printer.success(&format!("Created project: {} ({})", name, key));
    }

    Ok(())
}

async fn edit_project(
    ctx: Context,
    key: String,
    name: Option<String>,
    description: Option<String>,
    workspace: Option<String>,
) -> Result<()> {
    let ws = ctx.resolve_workspace(workspace.as_deref())?;

    let request = UpdateProject {
        name,
        key: None,
        description,
        is_private: None,
    };

    let project = ctx.client.update_project(&ws, &key, &request).await?;

    if ctx.printer.is_json() {
        ctx.printer.print(&project)?;
    } else {
        ctx.printer.success(&format!("Updated project: {}", key));
    }

    Ok(())
}

async fn delete_project(ctx: Context, key: String, workspace: Option<String>, yes: bool) -> Result<()> {
    let ws = ctx.resolve_workspace(workspace.as_deref())?;

    if !yes {
        let confirm: bool = dialoguer::Confirm::new()
            .with_prompt(format!("Are you sure you want to delete project '{}'?", key))
            .default(false)
            .interact()?;

        if !confirm {
            ctx.printer.info("Cancelled");
            return Ok(());
        }
    }

    ctx.client.delete_project(&ws, &key).await?;
    ctx.printer.success(&format!("Deleted project: {}", key));

    Ok(())
}
