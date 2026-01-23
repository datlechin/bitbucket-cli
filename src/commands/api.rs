use anyhow::Result;
use clap::Subcommand;

use super::Context;

/// Raw API access for AI agents and advanced users
#[derive(Subcommand, Debug)]
pub enum ApiCommands {
    /// Make a GET request to the Bitbucket API
    Get {
        /// API endpoint (e.g., /repositories/workspace/repo)
        endpoint: String,

        /// Query parameters (key=value format, can be repeated)
        #[arg(short = 'Q', long)]
        query: Vec<String>,
    },

    /// Make a POST request to the Bitbucket API
    Post {
        /// API endpoint
        endpoint: String,

        /// JSON body
        #[arg(short, long)]
        body: Option<String>,

        /// Read body from file
        #[arg(short, long)]
        file: Option<String>,
    },

    /// Make a PUT request to the Bitbucket API
    Put {
        /// API endpoint
        endpoint: String,

        /// JSON body
        #[arg(short, long)]
        body: Option<String>,

        /// Read body from file
        #[arg(short, long)]
        file: Option<String>,
    },

    /// Make a PATCH request to the Bitbucket API
    Patch {
        /// API endpoint
        endpoint: String,

        /// JSON body
        #[arg(short, long)]
        body: Option<String>,
    },

    /// Make a DELETE request to the Bitbucket API
    Delete {
        /// API endpoint
        endpoint: String,
    },

    /// List all available API endpoints
    Endpoints,

    /// Get the base API URL
    BaseUrl,

    /// Paginate through all results of a GET request
    Paginate {
        /// API endpoint
        endpoint: String,

        /// Maximum number of items to fetch
        #[arg(short, long)]
        max: Option<usize>,
    },

    /// Execute multiple API calls from a JSON file (batch mode)
    Batch {
        /// JSON file with API calls
        file: String,
    },

    /// GraphQL query (if available)
    Graphql {
        /// GraphQL query
        #[arg(short = 'Q', long)]
        query: String,

        /// Variables as JSON
        #[arg(long)]
        variables: Option<String>,
    },
}

pub async fn execute(cmd: ApiCommands, ctx: Context) -> Result<()> {
    match cmd {
        ApiCommands::Get { endpoint, query } => get(ctx, endpoint, query).await,
        ApiCommands::Post { endpoint, body, file } => post(ctx, endpoint, body, file).await,
        ApiCommands::Put { endpoint, body, file } => put(ctx, endpoint, body, file).await,
        ApiCommands::Patch { endpoint, body } => patch(ctx, endpoint, body).await,
        ApiCommands::Delete { endpoint } => delete(ctx, endpoint).await,
        ApiCommands::Endpoints => endpoints(ctx).await,
        ApiCommands::BaseUrl => base_url(ctx).await,
        ApiCommands::Paginate { endpoint, max } => paginate(ctx, endpoint, max).await,
        ApiCommands::Batch { file } => batch(ctx, file).await,
        ApiCommands::Graphql { query, variables } => graphql(ctx, query, variables).await,
    }
}

async fn get(ctx: Context, endpoint: String, query: Vec<String>) -> Result<()> {
    let endpoint = normalize_endpoint(&endpoint);

    let result: serde_json::Value = if query.is_empty() {
        ctx.client.get(&endpoint).await?
    } else {
        let params: Vec<(String, String)> = query
            .iter()
            .filter_map(|q| {
                let parts: Vec<&str> = q.splitn(2, '=').collect();
                if parts.len() == 2 {
                    Some((parts[0].to_string(), parts[1].to_string()))
                } else {
                    None
                }
            })
            .collect();
        ctx.client.get_with_params(&endpoint, &params).await?
    };

    ctx.printer.print(&result)?;
    Ok(())
}

async fn post(ctx: Context, endpoint: String, body: Option<String>, file: Option<String>) -> Result<()> {
    let endpoint = normalize_endpoint(&endpoint);

    let body_json: serde_json::Value = if let Some(file_path) = file {
        let content = std::fs::read_to_string(file_path)?;
        serde_json::from_str(&content)?
    } else if let Some(body_str) = body {
        serde_json::from_str(&body_str)?
    } else {
        serde_json::json!({})
    };

    let result: serde_json::Value = ctx.client.post(&endpoint, &body_json).await?;
    ctx.printer.print(&result)?;
    Ok(())
}

async fn put(ctx: Context, endpoint: String, body: Option<String>, file: Option<String>) -> Result<()> {
    let endpoint = normalize_endpoint(&endpoint);

    let body_json: serde_json::Value = if let Some(file_path) = file {
        let content = std::fs::read_to_string(file_path)?;
        serde_json::from_str(&content)?
    } else if let Some(body_str) = body {
        serde_json::from_str(&body_str)?
    } else {
        serde_json::json!({})
    };

    let result: serde_json::Value = ctx.client.put(&endpoint, &body_json).await?;
    ctx.printer.print(&result)?;
    Ok(())
}

async fn patch(ctx: Context, endpoint: String, body: Option<String>) -> Result<()> {
    let endpoint = normalize_endpoint(&endpoint);

    let body_json: serde_json::Value = if let Some(body_str) = body {
        serde_json::from_str(&body_str)?
    } else {
        serde_json::json!({})
    };

    let result: serde_json::Value = ctx.client.patch(&endpoint, &body_json).await?;
    ctx.printer.print(&result)?;
    Ok(())
}

async fn delete(ctx: Context, endpoint: String) -> Result<()> {
    let endpoint = normalize_endpoint(&endpoint);
    ctx.client.delete(&endpoint).await?;
    ctx.printer.success(&format!("Deleted: {}", endpoint));
    Ok(())
}

async fn endpoints(_ctx: Context) -> Result<()> {
    let endpoints = vec![
        // User
        ("GET", "/user", "Get current authenticated user"),
        ("GET", "/user/emails", "List user emails"),
        ("GET", "/user/ssh-keys", "List SSH keys"),
        
        // Workspaces
        ("GET", "/workspaces", "List workspaces"),
        ("GET", "/workspaces/{workspace}", "Get workspace"),
        ("GET", "/workspaces/{workspace}/members", "List workspace members"),
        ("GET", "/workspaces/{workspace}/projects", "List projects"),
        ("GET", "/workspaces/{workspace}/search/code", "Search code"),
        
        // Repositories
        ("GET", "/repositories/{workspace}", "List repositories"),
        ("GET", "/repositories/{workspace}/{repo}", "Get repository"),
        ("POST", "/repositories/{workspace}/{repo}", "Create repository"),
        ("PUT", "/repositories/{workspace}/{repo}", "Update repository"),
        ("DELETE", "/repositories/{workspace}/{repo}", "Delete repository"),
        ("POST", "/repositories/{workspace}/{repo}/forks", "Fork repository"),
        
        // Pull Requests
        ("GET", "/repositories/{workspace}/{repo}/pullrequests", "List pull requests"),
        ("POST", "/repositories/{workspace}/{repo}/pullrequests", "Create pull request"),
        ("GET", "/repositories/{workspace}/{repo}/pullrequests/{pr_id}", "Get pull request"),
        ("PUT", "/repositories/{workspace}/{repo}/pullrequests/{pr_id}", "Update pull request"),
        ("POST", "/repositories/{workspace}/{repo}/pullrequests/{pr_id}/merge", "Merge pull request"),
        ("POST", "/repositories/{workspace}/{repo}/pullrequests/{pr_id}/decline", "Decline pull request"),
        ("POST", "/repositories/{workspace}/{repo}/pullrequests/{pr_id}/approve", "Approve pull request"),
        
        // Branches
        ("GET", "/repositories/{workspace}/{repo}/refs/branches", "List branches"),
        ("POST", "/repositories/{workspace}/{repo}/refs/branches", "Create branch"),
        ("GET", "/repositories/{workspace}/{repo}/refs/tags", "List tags"),
        ("POST", "/repositories/{workspace}/{repo}/refs/tags", "Create tag"),
        
        // Commits
        ("GET", "/repositories/{workspace}/{repo}/commits", "List commits"),
        ("GET", "/repositories/{workspace}/{repo}/commit/{hash}", "Get commit"),
        ("GET", "/repositories/{workspace}/{repo}/diff/{spec}", "Get diff"),
        
        // Issues
        ("GET", "/repositories/{workspace}/{repo}/issues", "List issues"),
        ("POST", "/repositories/{workspace}/{repo}/issues", "Create issue"),
        ("GET", "/repositories/{workspace}/{repo}/issues/{issue_id}", "Get issue"),
        ("PUT", "/repositories/{workspace}/{repo}/issues/{issue_id}", "Update issue"),
        
        // Pipelines
        ("GET", "/repositories/{workspace}/{repo}/pipelines", "List pipelines"),
        ("POST", "/repositories/{workspace}/{repo}/pipelines", "Trigger pipeline"),
        ("GET", "/repositories/{workspace}/{repo}/pipelines/{uuid}", "Get pipeline"),
        ("POST", "/repositories/{workspace}/{repo}/pipelines/{uuid}/stopPipeline", "Stop pipeline"),
        
        // Webhooks
        ("GET", "/repositories/{workspace}/{repo}/hooks", "List webhooks"),
        ("POST", "/repositories/{workspace}/{repo}/hooks", "Create webhook"),
        ("PUT", "/repositories/{workspace}/{repo}/hooks/{uuid}", "Update webhook"),
        ("DELETE", "/repositories/{workspace}/{repo}/hooks/{uuid}", "Delete webhook"),
        
        // Source
        ("GET", "/repositories/{workspace}/{repo}/src/{commit}/{path}", "Get file/directory"),
        
        // Downloads
        ("GET", "/repositories/{workspace}/{repo}/downloads", "List downloads"),
        ("POST", "/repositories/{workspace}/{repo}/downloads", "Upload download"),
        ("DELETE", "/repositories/{workspace}/{repo}/downloads/{filename}", "Delete download"),
    ];

    println!("Bitbucket API Endpoints");
    println!("=======================\n");

    for (method, path, description) in endpoints {
        println!("{:7} {:60} {}", method, path, description);
    }

    Ok(())
}

async fn base_url(ctx: Context) -> Result<()> {
    println!("{}", ctx.client.base_url());
    Ok(())
}

async fn paginate(ctx: Context, endpoint: String, max: Option<usize>) -> Result<()> {
    let endpoint = normalize_endpoint(&endpoint);

    let mut all_values: Vec<serde_json::Value> = Vec::new();
    let mut next_url = Some(format!("{}{}", ctx.client.base_url(), endpoint));

    while let Some(url) = next_url {
        let page: serde_json::Value = ctx.client.get(&url).await?;

        if let Some(values) = page.get("values").and_then(|v| v.as_array()) {
            all_values.extend(values.clone());

            if let Some(max_items) = max {
                if all_values.len() >= max_items {
                    all_values.truncate(max_items);
                    break;
                }
            }
        }

        next_url = page
            .get("next")
            .and_then(|n| n.as_str())
            .map(|s| s.to_string());
    }

    ctx.printer.print(&all_values)?;
    Ok(())
}

async fn batch(ctx: Context, file: String) -> Result<()> {
    let content = std::fs::read_to_string(&file)?;
    let calls: Vec<BatchCall> = serde_json::from_str(&content)?;

    let mut results = Vec::new();

    for call in calls {
        let result = match call.method.to_uppercase().as_str() {
            "GET" => {
                let response: Result<serde_json::Value, _> = ctx.client.get(&call.endpoint).await;
                response.ok()
            }
            "POST" => {
                let body = call.body.unwrap_or(serde_json::json!({}));
                let response: Result<serde_json::Value, _> =
                    ctx.client.post(&call.endpoint, &body).await;
                response.ok()
            }
            "PUT" => {
                let body = call.body.unwrap_or(serde_json::json!({}));
                let response: Result<serde_json::Value, _> =
                    ctx.client.put(&call.endpoint, &body).await;
                response.ok()
            }
            "DELETE" => {
                let response = ctx.client.delete(&call.endpoint).await;
                response.ok().map(|_| serde_json::json!({"deleted": true}))
            }
            _ => None,
        };

        results.push(serde_json::json!({
            "endpoint": call.endpoint,
            "method": call.method,
            "success": result.is_some(),
            "result": result
        }));
    }

    ctx.printer.print(&results)?;
    Ok(())
}

#[derive(serde::Deserialize)]
struct BatchCall {
    method: String,
    endpoint: String,
    body: Option<serde_json::Value>,
}

async fn graphql(_ctx: Context, _query: String, _variables: Option<String>) -> Result<()> {
    anyhow::bail!("Bitbucket Cloud does not support GraphQL API. Use REST API instead.");
}

fn normalize_endpoint(endpoint: &str) -> String {
    if endpoint.starts_with('/') {
        endpoint.to_string()
    } else {
        format!("/{}", endpoint)
    }
}
