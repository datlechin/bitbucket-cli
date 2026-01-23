use anyhow::Result;
use clap::Subcommand;
use std::fs;

use crate::output::TableData;

use super::Context;

#[derive(Subcommand, Debug)]
pub enum SourceCommands {
    /// List files in a directory
    List {
        /// Path in repository (default: root)
        #[arg(default_value = "")]
        path: String,

        /// Commit/branch/tag (default: main branch)
        #[arg(short = 'R', long)]
        ref_name: Option<String>,

        /// Repository slug
        #[arg(short, long)]
        repo: Option<String>,

        /// Workspace slug
        #[arg(short, long)]
        workspace: Option<String>,
    },

    /// View file content
    View {
        /// File path in repository
        path: String,

        /// Commit/branch/tag (default: main branch)
        #[arg(short = 'R', long)]
        ref_name: Option<String>,

        /// Repository slug
        #[arg(short, long)]
        repo: Option<String>,

        /// Workspace slug
        #[arg(short, long)]
        workspace: Option<String>,

        /// Show raw content (no line numbers)
        #[arg(long)]
        raw: bool,
    },

    /// Download file
    Download {
        /// File path in repository
        path: String,

        /// Output file path
        #[arg(short, long)]
        output: Option<String>,

        /// Commit/branch/tag (default: main branch)
        #[arg(short = 'R', long)]
        ref_name: Option<String>,

        /// Repository slug
        #[arg(short, long)]
        repo: Option<String>,

        /// Workspace slug
        #[arg(short, long)]
        workspace: Option<String>,
    },
}

pub async fn execute(cmd: SourceCommands, ctx: Context) -> Result<()> {
    match cmd {
        SourceCommands::List {
            path,
            ref_name,
            repo,
            workspace,
        } => list(ctx, path, ref_name, repo, workspace).await,
        SourceCommands::View {
            path,
            ref_name,
            repo,
            workspace,
            raw,
        } => view(ctx, path, ref_name, repo, workspace, raw).await,
        SourceCommands::Download {
            path,
            output,
            ref_name,
            repo,
            workspace,
        } => download(ctx, path, output, ref_name, repo, workspace).await,
    }
}

async fn list(
    ctx: Context,
    path: String,
    ref_name: Option<String>,
    repo: Option<String>,
    workspace: Option<String>,
) -> Result<()> {
    let (ws, r) = ctx.resolve_workspace_repo(workspace.as_deref(), repo.as_deref())?;

    // Get the ref (default to main branch)
    let commit = match ref_name {
        Some(r) => r,
        None => {
            let repo_info = ctx.client.get_repository(&ws, &r).await?;
            repo_info
                .mainbranch
                .and_then(|b| b.name)
                .unwrap_or_else(|| "main".to_string())
        }
    };

    let files = ctx.client.list_files(&ws, &r, &commit, &path).await?;

    if ctx.printer.is_json() {
        ctx.printer.print_list(&files.values)?;
    } else {
        let mut table = TableData::new(vec!["Type", "Name", "Size"]);

        for file in &files.values {
            let file_type = file
                .entry_type
                .as_ref()
                .map(|t| {
                    if t == "commit_directory" {
                        "dir"
                    } else {
                        "file"
                    }
                })
                .unwrap_or("-");

            table.add_row(vec![
                file_type.to_string(),
                file.path.clone().unwrap_or_default(),
                file.size
                    .map(|s| crate::utils::format_size(Some(s)))
                    .unwrap_or_else(|| "-".to_string()),
            ]);
        }

        ctx.printer.print_table(&table)?;
    }

    Ok(())
}

async fn view(
    ctx: Context,
    path: String,
    ref_name: Option<String>,
    repo: Option<String>,
    workspace: Option<String>,
    raw: bool,
) -> Result<()> {
    let (ws, r) = ctx.resolve_workspace_repo(workspace.as_deref(), repo.as_deref())?;

    // Get the ref (default to main branch)
    let commit = match ref_name {
        Some(r) => r,
        None => {
            let repo_info = ctx.client.get_repository(&ws, &r).await?;
            repo_info
                .mainbranch
                .and_then(|b| b.name)
                .unwrap_or_else(|| "main".to_string())
        }
    };

    let content = ctx.client.get_file_content(&ws, &r, &commit, &path).await?;

    if ctx.printer.is_json() {
        ctx.printer.print(&serde_json::json!({
            "path": path,
            "ref": commit,
            "content": content
        }))?;
    } else if raw {
        print!("{}", content);
    } else {
        // Print with line numbers
        for (i, line) in content.lines().enumerate() {
            println!("{:>6} | {}", i + 1, line);
        }
    }

    Ok(())
}

async fn download(
    ctx: Context,
    path: String,
    output: Option<String>,
    ref_name: Option<String>,
    repo: Option<String>,
    workspace: Option<String>,
) -> Result<()> {
    let (ws, r) = ctx.resolve_workspace_repo(workspace.as_deref(), repo.as_deref())?;

    // Get the ref (default to main branch)
    let commit = match ref_name {
        Some(r) => r,
        None => {
            let repo_info = ctx.client.get_repository(&ws, &r).await?;
            repo_info
                .mainbranch
                .and_then(|b| b.name)
                .unwrap_or_else(|| "main".to_string())
        }
    };

    let content = ctx.client.get_file_raw(&ws, &r, &commit, &path).await?;

    let output_path = output.unwrap_or_else(|| {
        std::path::Path::new(&path)
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("download")
            .to_string()
    });

    fs::write(&output_path, content)?;
    ctx.printer.success(&format!("Downloaded to: {}", output_path));

    Ok(())
}
