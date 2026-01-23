use anyhow::Result;
use clap::Subcommand;
use std::fs;
use std::path::Path;

use crate::output::TableData;
use crate::utils;

use super::Context;

#[derive(Subcommand, Debug)]
pub enum DownloadCommands {
    /// List downloads
    List {
        /// Repository slug
        #[arg(short, long)]
        repo: Option<String>,

        /// Workspace slug
        #[arg(short, long)]
        workspace: Option<String>,
    },

    /// Upload a file
    Upload {
        /// File path to upload
        file: String,

        /// Repository slug
        #[arg(short, long)]
        repo: Option<String>,

        /// Workspace slug
        #[arg(short, long)]
        workspace: Option<String>,
    },

    /// Download a file
    Get {
        /// File name to download
        filename: String,

        /// Output path
        #[arg(short, long)]
        output: Option<String>,

        /// Repository slug
        #[arg(short, long)]
        repo: Option<String>,

        /// Workspace slug
        #[arg(short, long)]
        workspace: Option<String>,
    },

    /// Delete a download
    Delete {
        /// File name to delete
        filename: String,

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
}

pub async fn execute(cmd: DownloadCommands, ctx: Context) -> Result<()> {
    match cmd {
        DownloadCommands::List { repo, workspace } => list(ctx, repo, workspace).await,
        DownloadCommands::Upload {
            file,
            repo,
            workspace,
        } => upload(ctx, file, repo, workspace).await,
        DownloadCommands::Get {
            filename,
            output,
            repo,
            workspace,
        } => get(ctx, filename, output, repo, workspace).await,
        DownloadCommands::Delete {
            filename,
            repo,
            workspace,
            yes,
        } => delete(ctx, filename, repo, workspace, yes).await,
    }
}

async fn list(ctx: Context, repo: Option<String>, workspace: Option<String>) -> Result<()> {
    let (ws, r) = ctx.resolve_workspace_repo(workspace.as_deref(), repo.as_deref())?;
    let downloads = ctx.client.list_downloads(&ws, &r).await?;

    if ctx.printer.is_json() {
        ctx.printer.print_list(&downloads.values)?;
    } else {
        let mut table = TableData::new(vec!["Name", "Size", "Downloads", "Created"]);

        for download in &downloads.values {
            table.add_row(vec![
                download.name.clone().unwrap_or_default(),
                utils::format_size(download.size),
                download.downloads.map(|d| d.to_string()).unwrap_or_default(),
                utils::format_time(download.created_on.as_ref()),
            ]);
        }

        ctx.printer.print_table(&table)?;
    }

    Ok(())
}

async fn upload(ctx: Context, file: String, repo: Option<String>, workspace: Option<String>) -> Result<()> {
    let (ws, r) = ctx.resolve_workspace_repo(workspace.as_deref(), repo.as_deref())?;

    let path = Path::new(&file);
    if !path.exists() {
        anyhow::bail!("File not found: {}", file);
    }

    let filename = path
        .file_name()
        .and_then(|n| n.to_str())
        .ok_or_else(|| anyhow::anyhow!("Invalid filename"))?;

    let content = fs::read(path)?;

    ctx.printer.info(&format!("Uploading {}...", filename));
    ctx.client.upload_download(&ws, &r, filename, content).await?;

    ctx.printer.success(&format!("Uploaded: {}", filename));

    Ok(())
}

async fn get(
    ctx: Context,
    filename: String,
    output: Option<String>,
    repo: Option<String>,
    workspace: Option<String>,
) -> Result<()> {
    let (ws, r) = ctx.resolve_workspace_repo(workspace.as_deref(), repo.as_deref())?;

    // Get download URL
    let downloads = ctx.client.list_downloads(&ws, &r).await?;
    let download = downloads
        .values
        .iter()
        .find(|d| d.name.as_deref() == Some(&filename))
        .ok_or_else(|| anyhow::anyhow!("Download not found: {}", filename))?;

    let download_url = download
        .links
        .as_ref()
        .and_then(|l| l.self_link.as_ref())
        .map(|l| l.href.clone())
        .ok_or_else(|| anyhow::anyhow!("Could not get download URL"))?;

    ctx.printer.info(&format!("Downloading {}...", filename));
    let content = ctx.client.download_file(&download_url).await?;

    let output_path = output.unwrap_or(filename.clone());
    fs::write(&output_path, content)?;

    ctx.printer.success(&format!("Downloaded to: {}", output_path));

    Ok(())
}

async fn delete(
    ctx: Context,
    filename: String,
    repo: Option<String>,
    workspace: Option<String>,
    yes: bool,
) -> Result<()> {
    let (ws, r) = ctx.resolve_workspace_repo(workspace.as_deref(), repo.as_deref())?;

    if !yes {
        let confirm: bool = dialoguer::Confirm::new()
            .with_prompt(format!("Are you sure you want to delete '{}'?", filename))
            .default(false)
            .interact()?;

        if !confirm {
            ctx.printer.info("Cancelled");
            return Ok(());
        }
    }

    ctx.client.delete_download(&ws, &r, &filename).await?;
    ctx.printer.success(&format!("Deleted: {}", filename));

    Ok(())
}
