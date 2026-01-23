use anyhow::Result;
use clap::Subcommand;

use crate::models::{
    PipelineVariable, TriggerPipeline, TriggerPipelineSelector, TriggerPipelineTarget,
    UpdatePipelineConfig,
};
use crate::output::TableData;
use crate::utils;

use super::Context;

#[derive(Subcommand, Debug)]
pub enum PipelineCommands {
    /// List pipelines
    List {
        /// Repository slug
        #[arg(short, long)]
        repo: Option<String>,

        /// Workspace slug
        #[arg(short, long)]
        workspace: Option<String>,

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

    /// View a pipeline
    View {
        /// Pipeline UUID or build number
        pipeline: String,

        /// Repository slug
        #[arg(short, long)]
        repo: Option<String>,

        /// Workspace slug
        #[arg(short, long)]
        workspace: Option<String>,
    },

    /// Trigger a new pipeline
    Run {
        /// Branch to run pipeline on
        #[arg(short, long)]
        branch: Option<String>,

        /// Tag to run pipeline on
        #[arg(short, long)]
        tag: Option<String>,

        /// Commit to run pipeline on
        #[arg(short, long)]
        commit: Option<String>,

        /// Custom pipeline to run (selector pattern)
        #[arg(long)]
        custom: Option<String>,

        /// Pipeline variables (key=value format, can be repeated)
        #[arg(long, value_parser = parse_variable)]
        var: Vec<(String, String)>,

        /// Repository slug
        #[arg(short, long)]
        repo: Option<String>,

        /// Workspace slug
        #[arg(short, long)]
        workspace: Option<String>,
    },

    /// Stop a running pipeline
    Stop {
        /// Pipeline UUID
        pipeline: String,

        /// Repository slug
        #[arg(short, long)]
        repo: Option<String>,

        /// Workspace slug
        #[arg(short, long)]
        workspace: Option<String>,
    },

    /// List pipeline steps
    Steps {
        /// Pipeline UUID
        pipeline: String,

        /// Repository slug
        #[arg(short, long)]
        repo: Option<String>,

        /// Workspace slug
        #[arg(short, long)]
        workspace: Option<String>,
    },

    /// Get step logs
    Logs {
        /// Pipeline UUID
        pipeline: String,

        /// Step UUID
        step: String,

        /// Repository slug
        #[arg(short, long)]
        repo: Option<String>,

        /// Workspace slug
        #[arg(short, long)]
        workspace: Option<String>,
    },

    /// Show pipeline configuration
    Config {
        /// Repository slug
        #[arg(short, long)]
        repo: Option<String>,

        /// Workspace slug
        #[arg(short, long)]
        workspace: Option<String>,
    },

    /// Enable pipelines for a repository
    Enable {
        /// Repository slug
        #[arg(short, long)]
        repo: Option<String>,

        /// Workspace slug
        #[arg(short, long)]
        workspace: Option<String>,
    },

    /// Disable pipelines for a repository
    Disable {
        /// Repository slug
        #[arg(short, long)]
        repo: Option<String>,

        /// Workspace slug
        #[arg(short, long)]
        workspace: Option<String>,
    },

    /// List pipeline variables
    Variables {
        /// Repository slug
        #[arg(short, long)]
        repo: Option<String>,

        /// Workspace slug
        #[arg(short, long)]
        workspace: Option<String>,
    },

    /// Set a pipeline variable
    SetVariable {
        /// Variable key
        key: String,

        /// Variable value
        value: String,

        /// Mark as secured (hidden)
        #[arg(long)]
        secured: bool,

        /// Repository slug
        #[arg(short, long)]
        repo: Option<String>,

        /// Workspace slug
        #[arg(short, long)]
        workspace: Option<String>,
    },

    /// Delete a pipeline variable
    DeleteVariable {
        /// Variable UUID
        uuid: String,

        /// Repository slug
        #[arg(short, long)]
        repo: Option<String>,

        /// Workspace slug
        #[arg(short, long)]
        workspace: Option<String>,
    },
}

fn parse_variable(s: &str) -> Result<(String, String), String> {
    let parts: Vec<&str> = s.splitn(2, '=').collect();
    if parts.len() != 2 {
        return Err(format!("Invalid variable format: {}. Use key=value", s));
    }
    Ok((parts[0].to_string(), parts[1].to_string()))
}

pub async fn execute(cmd: PipelineCommands, ctx: Context) -> Result<()> {
    match cmd {
        PipelineCommands::List {
            repo,
            workspace,
            sort,
            page,
            limit,
        } => list(ctx, repo, workspace, sort, page, limit).await,
        PipelineCommands::View {
            pipeline,
            repo,
            workspace,
        } => view(ctx, pipeline, repo, workspace).await,
        PipelineCommands::Run {
            branch,
            tag,
            commit: _,
            custom,
            var,
            repo,
            workspace,
        } => run(ctx, branch, tag, custom, var, repo, workspace).await,
        PipelineCommands::Stop {
            pipeline,
            repo,
            workspace,
        } => stop(ctx, pipeline, repo, workspace).await,
        PipelineCommands::Steps {
            pipeline,
            repo,
            workspace,
        } => steps(ctx, pipeline, repo, workspace).await,
        PipelineCommands::Logs {
            pipeline,
            step,
            repo,
            workspace,
        } => logs(ctx, pipeline, step, repo, workspace).await,
        PipelineCommands::Config { repo, workspace } => config(ctx, repo, workspace).await,
        PipelineCommands::Enable { repo, workspace } => enable(ctx, repo, workspace).await,
        PipelineCommands::Disable { repo, workspace } => disable(ctx, repo, workspace).await,
        PipelineCommands::Variables { repo, workspace } => variables(ctx, repo, workspace).await,
        PipelineCommands::SetVariable {
            key,
            value,
            secured,
            repo,
            workspace,
        } => set_variable(ctx, key, value, secured, repo, workspace).await,
        PipelineCommands::DeleteVariable {
            uuid,
            repo,
            workspace,
        } => delete_variable(ctx, uuid, repo, workspace).await,
    }
}

async fn list(
    ctx: Context,
    repo: Option<String>,
    workspace: Option<String>,
    sort: Option<String>,
    page: Option<u32>,
    limit: Option<u32>,
) -> Result<()> {
    let (ws, r) = ctx.resolve_workspace_repo(workspace.as_deref(), repo.as_deref())?;
    let pipelines = ctx
        .client
        .list_pipelines(&ws, &r, sort.as_deref(), page, limit)
        .await?;

    if ctx.printer.is_json() {
        ctx.printer.print_list(&pipelines.values)?;
    } else {
        let mut table = TableData::new(vec!["#", "State", "Result", "Branch", "Duration", "Created"]);

        for pipeline in &pipelines.values {
            let target_ref = pipeline
                .target
                .as_ref()
                .and_then(|t| t.ref_name.clone())
                .unwrap_or_default();

            table.add_row(vec![
                pipeline.build_number.map(|n| n.to_string()).unwrap_or_default(),
                pipeline.state_name(),
                pipeline.result_name(),
                target_ref,
                utils::format_duration(pipeline.duration_in_seconds),
                utils::format_time(pipeline.created_on.as_ref()),
            ]);
        }

        ctx.printer.print_table(&table)?;
    }

    Ok(())
}

async fn view(ctx: Context, pipeline: String, repo: Option<String>, workspace: Option<String>) -> Result<()> {
    let (ws, r) = ctx.resolve_workspace_repo(workspace.as_deref(), repo.as_deref())?;

    // Format UUID if needed
    let pipeline_uuid = if pipeline.starts_with('{') {
        pipeline
    } else {
        format!("{{{}}}", pipeline)
    };

    let pipeline_info = ctx.client.get_pipeline(&ws, &r, &pipeline_uuid).await?;

    if ctx.printer.is_json() {
        ctx.printer.print(&pipeline_info)?;
    } else {
        println!(
            "Pipeline #{}: {}",
            pipeline_info.build_number.unwrap_or(0),
            pipeline_info.state_name()
        );
        println!("Result: {}", pipeline_info.result_name());

        if let Some(target) = &pipeline_info.target {
            println!(
                "Ref: {} ({})",
                target.ref_name.as_deref().unwrap_or("-"),
                target.ref_type.as_deref().unwrap_or("-")
            );
        }

        println!("Created: {}", utils::format_time(pipeline_info.created_on.as_ref()));
        if let Some(completed) = &pipeline_info.completed_on {
            println!("Completed: {}", utils::format_time(Some(completed)));
        }
        println!(
            "Duration: {}",
            utils::format_duration(pipeline_info.duration_in_seconds)
        );

        if let Some(creator) = &pipeline_info.creator {
            println!("Triggered by: {}", creator.name());
        }

        if let Some(links) = &pipeline_info.links {
            if let Some(html) = &links.html {
                println!("\nURL: {}", html.href);
            }
        }
    }

    Ok(())
}

async fn run(
    ctx: Context,
    branch: Option<String>,
    tag: Option<String>,
    custom: Option<String>,
    vars: Vec<(String, String)>,
    repo: Option<String>,
    workspace: Option<String>,
) -> Result<()> {
    let (ws, r) = ctx.resolve_workspace_repo(workspace.as_deref(), repo.as_deref())?;

    // Determine ref type and name
    let (ref_type, ref_name) = if let Some(t) = tag {
        ("tag", t)
    } else if let Some(b) = branch {
        ("branch", b)
    } else {
        // Use current branch
        ("branch", utils::current_branch()?)
    };

    let selector = custom.map(|pattern| TriggerPipelineSelector {
        selector_type: "custom".to_string(),
        pattern,
    });

    let variables = if vars.is_empty() {
        None
    } else {
        Some(
            vars.into_iter()
                .map(|(key, value)| PipelineVariable {
                    key,
                    value,
                    secured: None,
                })
                .collect(),
        )
    };

    let request = TriggerPipeline {
        target: TriggerPipelineTarget {
            ref_type: ref_type.to_string(),
            ref_name: ref_name.clone(),
            target_type: "pipeline_ref_target".to_string(),
            selector,
        },
        variables,
    };

    let pipeline = ctx.client.trigger_pipeline(&ws, &r, &request).await?;

    if ctx.printer.is_json() {
        ctx.printer.print(&pipeline)?;
    } else {
        ctx.printer.success(&format!(
            "Triggered pipeline #{} on {} '{}'",
            pipeline.build_number.unwrap_or(0),
            ref_type,
            ref_name
        ));

        if let Some(links) = &pipeline.links {
            if let Some(html) = &links.html {
                println!("URL: {}", html.href);
            }
        }
    }

    Ok(())
}

async fn stop(ctx: Context, pipeline: String, repo: Option<String>, workspace: Option<String>) -> Result<()> {
    let (ws, r) = ctx.resolve_workspace_repo(workspace.as_deref(), repo.as_deref())?;

    let pipeline_uuid = if pipeline.starts_with('{') {
        pipeline.clone()
    } else {
        format!("{{{}}}", pipeline)
    };

    ctx.client.stop_pipeline(&ws, &r, &pipeline_uuid).await?;
    ctx.printer.success(&format!("Stopped pipeline {}", pipeline));

    Ok(())
}

async fn steps(ctx: Context, pipeline: String, repo: Option<String>, workspace: Option<String>) -> Result<()> {
    let (ws, r) = ctx.resolve_workspace_repo(workspace.as_deref(), repo.as_deref())?;

    let pipeline_uuid = if pipeline.starts_with('{') {
        pipeline
    } else {
        format!("{{{}}}", pipeline)
    };

    let steps = ctx.client.list_pipeline_steps(&ws, &r, &pipeline_uuid).await?;

    if ctx.printer.is_json() {
        ctx.printer.print_list(&steps.values)?;
    } else {
        let mut table = TableData::new(vec!["Name", "State", "Result", "Duration", "Started"]);

        for step in &steps.values {
            table.add_row(vec![
                step.name.clone().unwrap_or_default(),
                step.state_name(),
                step.result_name(),
                utils::format_duration(step.duration_in_seconds),
                utils::format_time(step.started_on.as_ref()),
            ]);
        }

        ctx.printer.print_table(&table)?;
    }

    Ok(())
}

async fn logs(
    ctx: Context,
    pipeline: String,
    step: String,
    repo: Option<String>,
    workspace: Option<String>,
) -> Result<()> {
    let (ws, r) = ctx.resolve_workspace_repo(workspace.as_deref(), repo.as_deref())?;

    let pipeline_uuid = if pipeline.starts_with('{') {
        pipeline
    } else {
        format!("{{{}}}", pipeline)
    };

    let step_uuid = if step.starts_with('{') {
        step
    } else {
        format!("{{{}}}", step)
    };

    let log = ctx
        .client
        .get_pipeline_step_log(&ws, &r, &pipeline_uuid, &step_uuid)
        .await?;

    if ctx.printer.is_json() {
        ctx.printer.print(&serde_json::json!({ "log": log }))?;
    } else {
        println!("{}", log);
    }

    Ok(())
}

async fn config(ctx: Context, repo: Option<String>, workspace: Option<String>) -> Result<()> {
    let (ws, r) = ctx.resolve_workspace_repo(workspace.as_deref(), repo.as_deref())?;
    let config = ctx.client.get_pipeline_config(&ws, &r).await?;

    if ctx.printer.is_json() {
        ctx.printer.print(&config)?;
    } else {
        println!(
            "Pipelines enabled: {}",
            if config.enabled.unwrap_or(false) {
                "Yes"
            } else {
                "No"
            }
        );
    }

    Ok(())
}

async fn enable(ctx: Context, repo: Option<String>, workspace: Option<String>) -> Result<()> {
    let (ws, r) = ctx.resolve_workspace_repo(workspace.as_deref(), repo.as_deref())?;

    let request = UpdatePipelineConfig { enabled: true };
    let config = ctx.client.update_pipeline_config(&ws, &r, &request).await?;

    if ctx.printer.is_json() {
        ctx.printer.print(&config)?;
    } else {
        ctx.printer.success("Pipelines enabled");
    }

    Ok(())
}

async fn disable(ctx: Context, repo: Option<String>, workspace: Option<String>) -> Result<()> {
    let (ws, r) = ctx.resolve_workspace_repo(workspace.as_deref(), repo.as_deref())?;

    let request = UpdatePipelineConfig { enabled: false };
    let config = ctx.client.update_pipeline_config(&ws, &r, &request).await?;

    if ctx.printer.is_json() {
        ctx.printer.print(&config)?;
    } else {
        ctx.printer.success("Pipelines disabled");
    }

    Ok(())
}

async fn variables(ctx: Context, repo: Option<String>, workspace: Option<String>) -> Result<()> {
    let (ws, r) = ctx.resolve_workspace_repo(workspace.as_deref(), repo.as_deref())?;
    let variables = ctx.client.list_repository_variables(&ws, &r).await?;

    if ctx.printer.is_json() {
        ctx.printer.print_list(&variables.values)?;
    } else {
        let mut table = TableData::new(vec!["Key", "Value", "Secured", "UUID"]);

        for var in &variables.values {
            table.add_row(vec![
                var.key.clone().unwrap_or_default(),
                if var.secured.unwrap_or(false) {
                    "********".to_string()
                } else {
                    var.value.clone().unwrap_or_default()
                },
                if var.secured.unwrap_or(false) {
                    "Yes"
                } else {
                    "No"
                }
                .to_string(),
                var.uuid.clone().unwrap_or_default(),
            ]);
        }

        ctx.printer.print_table(&table)?;
    }

    Ok(())
}

async fn set_variable(
    ctx: Context,
    key: String,
    value: String,
    secured: bool,
    repo: Option<String>,
    workspace: Option<String>,
) -> Result<()> {
    let (ws, r) = ctx.resolve_workspace_repo(workspace.as_deref(), repo.as_deref())?;

    let variable = ctx
        .client
        .create_repository_variable(&ws, &r, &key, &value, secured)
        .await?;

    if ctx.printer.is_json() {
        ctx.printer.print(&variable)?;
    } else {
        ctx.printer.success(&format!("Set variable: {}", key));
    }

    Ok(())
}

async fn delete_variable(
    ctx: Context,
    uuid: String,
    repo: Option<String>,
    workspace: Option<String>,
) -> Result<()> {
    let (ws, r) = ctx.resolve_workspace_repo(workspace.as_deref(), repo.as_deref())?;

    let variable_uuid = if uuid.starts_with('{') {
        uuid.clone()
    } else {
        format!("{{{}}}", uuid)
    };

    ctx.client
        .delete_repository_variable(&ws, &r, &variable_uuid)
        .await?;
    ctx.printer.success(&format!("Deleted variable: {}", uuid));

    Ok(())
}
