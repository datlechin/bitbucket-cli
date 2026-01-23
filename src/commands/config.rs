use anyhow::Result;
use clap::Subcommand;

use super::Context;
use crate::Config;

#[derive(Subcommand, Debug)]
pub enum ConfigCommands {
    /// Show current configuration
    Show,

    /// Set a configuration value
    Set {
        /// Configuration key
        key: String,

        /// Configuration value
        value: String,
    },

    /// Get a configuration value
    Get {
        /// Configuration key
        key: String,
    },

    /// Reset configuration to defaults
    Reset {
        /// Skip confirmation
        #[arg(short, long)]
        yes: bool,
    },

    /// Show configuration file path
    Path,

    /// Initialize configuration interactively
    Init,
}

pub async fn execute(cmd: ConfigCommands, ctx: Context) -> Result<()> {
    match cmd {
        ConfigCommands::Show => show(ctx).await,
        ConfigCommands::Set { key, value } => set(ctx, key, value).await,
        ConfigCommands::Get { key } => get(ctx, key).await,
        ConfigCommands::Reset { yes } => reset(ctx, yes).await,
        ConfigCommands::Path => path(ctx).await,
        ConfigCommands::Init => init(ctx).await,
    }
}

async fn show(ctx: Context) -> Result<()> {
    if ctx.printer.is_json() {
        ctx.printer.print(&ctx.config)?;
    } else {
        println!("Current Configuration:");
        println!("=====================\n");
        println!(
            "Default workspace: {}",
            ctx.config
                .default_workspace
                .as_deref()
                .unwrap_or("(not set)")
        );
        println!(
            "Default repository: {}",
            ctx.config
                .default_repository
                .as_deref()
                .unwrap_or("(not set)")
        );
        println!("Output format: {}", ctx.config.output_format);
        println!("API URL: {}", ctx.config.api_url);
        println!("Color output: {}", ctx.config.color);
        println!("Page size: {}", ctx.config.page_size);
        println!(
            "Editor: {}",
            ctx.config.editor.as_deref().unwrap_or("(system default)")
        );
        println!(
            "Pager: {}",
            ctx.config.pager.as_deref().unwrap_or("(system default)")
        );
        println!(
            "OAuth Client ID: {}",
            ctx.config
                .oauth_client_id
                .as_deref()
                .unwrap_or("(not set)")
        );
        println!(
            "OAuth Client Secret: {}",
            if ctx.config.oauth_client_secret.is_some() {
                "****** (set)"
            } else {
                "(not set)"
            }
        );

        if !ctx.config.aliases.is_empty() {
            println!("\nAliases:");
            for (alias, command) in &ctx.config.aliases {
                println!("  {} = {}", alias, command);
            }
        }
    }

    Ok(())
}

async fn set(ctx: Context, key: String, value: String) -> Result<()> {
    let mut config = ctx.config.clone();

    match key.as_str() {
        "default_workspace" | "workspace" => {
            config.default_workspace = Some(value.clone());
        }
        "default_repository" | "repo" => {
            config.default_repository = Some(value.clone());
        }
        "output_format" | "format" => {
            config.output_format = match value.as_str() {
                "table" => crate::output::OutputFormat::Table,
                "json" => crate::output::OutputFormat::Json,
                "json-pretty" => crate::output::OutputFormat::JsonPretty,
                "quiet" => crate::output::OutputFormat::Quiet,
                "tsv" => crate::output::OutputFormat::Tsv,
                "csv" => crate::output::OutputFormat::Csv,
                "yaml" => crate::output::OutputFormat::Yaml,
                _ => anyhow::bail!("Invalid output format: {}", value),
            };
        }
        "api_url" => {
            config.api_url = value.clone();
        }
        "color" => {
            config.color = value.parse().unwrap_or(true);
        }
        "page_size" => {
            config.page_size = value.parse()?;
        }
        "editor" => {
            config.editor = Some(value.clone());
        }
        "pager" => {
            config.pager = Some(value.clone());
        }
        "oauth_client_id" => {
            config.oauth_client_id = Some(value.clone());
        }
        "oauth_client_secret" => {
            config.oauth_client_secret = Some(value.clone());
        }
        _ if key.starts_with("alias.") => {
            let alias_name = key.strip_prefix("alias.").unwrap();
            config.aliases.insert(alias_name.to_string(), value.clone());
        }
        _ => {
            anyhow::bail!(
                "Unknown configuration key: {}. Valid keys are: \
                 default_workspace, default_repository, output_format, api_url, \
                 color, page_size, editor, pager, oauth_client_id, oauth_client_secret, alias.<name>",
                key
            );
        }
    }

    config.save()?;
    ctx.printer.success(&format!("Set {} = {}", key, value));

    Ok(())
}

async fn get(ctx: Context, key: String) -> Result<()> {
    let value = match key.as_str() {
        "default_workspace" | "workspace" => ctx
            .config
            .default_workspace
            .clone()
            .unwrap_or_default(),
        "default_repository" | "repo" => ctx
            .config
            .default_repository
            .clone()
            .unwrap_or_default(),
        "output_format" | "format" => ctx.config.output_format.to_string(),
        "api_url" => ctx.config.api_url.clone(),
        "color" => ctx.config.color.to_string(),
        "page_size" => ctx.config.page_size.to_string(),
        "editor" => ctx.config.editor.clone().unwrap_or_default(),
        "pager" => ctx.config.pager.clone().unwrap_or_default(),
        "oauth_client_id" => ctx.config.oauth_client_id.clone().unwrap_or_default(),
        "oauth_client_secret" => ctx.config.oauth_client_secret.clone().unwrap_or_default(),
        _ if key.starts_with("alias.") => {
            let alias_name = key.strip_prefix("alias.").unwrap();
            ctx.config
                .aliases
                .get(alias_name)
                .cloned()
                .unwrap_or_default()
        }
        _ => {
            anyhow::bail!("Unknown configuration key: {}", key);
        }
    };

    if ctx.printer.is_json() {
        ctx.printer.print(&serde_json::json!({ key: value }))?;
    } else {
        println!("{}", value);
    }

    Ok(())
}

async fn reset(ctx: Context, yes: bool) -> Result<()> {
    if !yes {
        let confirm: bool = dialoguer::Confirm::new()
            .with_prompt("Are you sure you want to reset configuration to defaults?")
            .default(false)
            .interact()?;

        if !confirm {
            ctx.printer.info("Cancelled");
            return Ok(());
        }
    }

    let config = Config::default();
    config.save()?;
    ctx.printer.success("Configuration reset to defaults");

    Ok(())
}

async fn path(ctx: Context) -> Result<()> {
    let path = Config::config_path()?;

    if ctx.printer.is_json() {
        ctx.printer.print(&serde_json::json!({ "path": path.display().to_string() }))?;
    } else {
        println!("{}", path.display());
    }

    Ok(())
}

async fn init(ctx: Context) -> Result<()> {
    println!("Bitbucket CLI Configuration Setup");
    println!("==================================\n");

    // Default workspace
    let workspace: String = dialoguer::Input::new()
        .with_prompt("Default workspace (slug)")
        .allow_empty(true)
        .interact_text()?;

    let mut config = ctx.config.clone();
    if !workspace.is_empty() {
        config.default_workspace = Some(workspace);
    }

    // Default output format
    let formats = vec!["table", "json", "json-pretty", "quiet", "tsv", "csv"];
    let format_idx = dialoguer::Select::new()
        .with_prompt("Default output format")
        .items(&formats)
        .default(0)
        .interact()?;

    config.output_format = match formats[format_idx] {
        "table" => crate::output::OutputFormat::Table,
        "json" => crate::output::OutputFormat::Json,
        "json-pretty" => crate::output::OutputFormat::JsonPretty,
        "quiet" => crate::output::OutputFormat::Quiet,
        "tsv" => crate::output::OutputFormat::Tsv,
        "csv" => crate::output::OutputFormat::Csv,
        _ => crate::output::OutputFormat::Table,
    };

    // Color output
    config.color = dialoguer::Confirm::new()
        .with_prompt("Enable color output")
        .default(true)
        .interact()?;

    // Page size
    let page_size: u32 = dialoguer::Input::new()
        .with_prompt("Items per page")
        .default(25)
        .interact_text()?;
    config.page_size = page_size;

    config.save()?;
    ctx.printer.success("Configuration saved");

    Ok(())
}
