use anyhow::{Context, Result};
use std::process::Command;

/// Get the current git branch name
pub fn current_branch() -> Result<String> {
    let output = Command::new("git")
        .args(["rev-parse", "--abbrev-ref", "HEAD"])
        .output()
        .context("Failed to execute git command")?;

    if output.status.success() {
        Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
    } else {
        anyhow::bail!("Not in a git repository or git not available")
    }
}

/// Get the current commit hash
pub fn current_commit() -> Result<String> {
    let output = Command::new("git")
        .args(["rev-parse", "HEAD"])
        .output()
        .context("Failed to execute git command")?;

    if output.status.success() {
        Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
    } else {
        anyhow::bail!("Not in a git repository or git not available")
    }
}

/// Get the short commit hash
pub fn current_commit_short() -> Result<String> {
    let output = Command::new("git")
        .args(["rev-parse", "--short", "HEAD"])
        .output()
        .context("Failed to execute git command")?;

    if output.status.success() {
        Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
    } else {
        anyhow::bail!("Not in a git repository or git not available")
    }
}

/// Get the remote URL for origin
pub fn get_remote_url(remote: &str) -> Result<String> {
    let output = Command::new("git")
        .args(["remote", "get-url", remote])
        .output()
        .context("Failed to execute git command")?;

    if output.status.success() {
        Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
    } else {
        anyhow::bail!("Remote '{}' not found", remote)
    }
}

/// Parse workspace and repository from a Bitbucket remote URL
pub fn parse_remote_url(url: &str) -> Option<(String, String)> {
    let url = url.trim();

    // SSH format: git@bitbucket.org:workspace/repo.git
    if let Some(path) = url.strip_prefix("git@bitbucket.org:") {
        let path = path.trim_end_matches(".git");
        let parts: Vec<&str> = path.split('/').collect();
        if parts.len() >= 2 {
            return Some((parts[0].to_string(), parts[1].to_string()));
        }
    }

    // HTTPS format: https://bitbucket.org/workspace/repo.git
    // or https://username@bitbucket.org/workspace/repo.git
    if url.contains("bitbucket.org") {
        if let Ok(parsed) = url::Url::parse(url) {
            let path = parsed
                .path()
                .trim_start_matches('/')
                .trim_end_matches(".git");
            let parts: Vec<&str> = path.split('/').collect();
            if parts.len() >= 2 {
                return Some((parts[0].to_string(), parts[1].to_string()));
            }
        }
    }

    None
}

/// Get workspace and repository from current directory's git remote
pub fn get_repo_from_remote() -> Result<(String, String)> {
    let url = get_remote_url("origin")?;
    parse_remote_url(&url).context("Could not parse Bitbucket URL from remote")
}

/// Clone a repository
pub fn clone_repo(url: &str, path: Option<&str>) -> Result<()> {
    let mut args = vec!["clone", url];
    if let Some(p) = path {
        args.push(p);
    }

    let status = Command::new("git")
        .args(&args)
        .status()
        .context("Failed to execute git clone")?;

    if status.success() {
        Ok(())
    } else {
        anyhow::bail!("git clone failed")
    }
}

/// Check if current directory is a git repository
pub fn is_git_repo() -> bool {
    Command::new("git")
        .args(["rev-parse", "--git-dir"])
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
}

/// Get the root directory of the git repository
pub fn repo_root() -> Result<String> {
    let output = Command::new("git")
        .args(["rev-parse", "--show-toplevel"])
        .output()
        .context("Failed to execute git command")?;

    if output.status.success() {
        Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
    } else {
        anyhow::bail!("Not in a git repository")
    }
}

/// Get uncommitted changes status
pub fn has_uncommitted_changes() -> Result<bool> {
    let output = Command::new("git")
        .args(["status", "--porcelain"])
        .output()
        .context("Failed to execute git command")?;

    if output.status.success() {
        Ok(!output.stdout.is_empty())
    } else {
        anyhow::bail!("Failed to check git status")
    }
}

/// Push to remote
pub fn push(remote: &str, branch: &str, force: bool, set_upstream: bool) -> Result<()> {
    let mut args = vec!["push"];

    if force {
        args.push("--force");
    }
    if set_upstream {
        args.push("-u");
    }

    args.push(remote);
    args.push(branch);

    let status = Command::new("git")
        .args(&args)
        .status()
        .context("Failed to execute git push")?;

    if status.success() {
        Ok(())
    } else {
        anyhow::bail!("git push failed")
    }
}

/// Fetch from remote
pub fn fetch(remote: &str, prune: bool) -> Result<()> {
    let mut args = vec!["fetch", remote];
    if prune {
        args.push("--prune");
    }

    let status = Command::new("git")
        .args(&args)
        .status()
        .context("Failed to execute git fetch")?;

    if status.success() {
        Ok(())
    } else {
        anyhow::bail!("git fetch failed")
    }
}

/// Checkout a branch
pub fn checkout(branch: &str, create: bool) -> Result<()> {
    let mut args = vec!["checkout"];
    if create {
        args.push("-b");
    }
    args.push(branch);

    let status = Command::new("git")
        .args(&args)
        .status()
        .context("Failed to execute git checkout")?;

    if status.success() {
        Ok(())
    } else {
        anyhow::bail!("git checkout failed")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_ssh_url() {
        let url = "git@bitbucket.org:myworkspace/myrepo.git";
        let result = parse_remote_url(url);
        assert_eq!(
            result,
            Some(("myworkspace".to_string(), "myrepo".to_string()))
        );
    }

    #[test]
    fn test_parse_https_url() {
        let url = "https://bitbucket.org/myworkspace/myrepo.git";
        let result = parse_remote_url(url);
        assert_eq!(
            result,
            Some(("myworkspace".to_string(), "myrepo".to_string()))
        );
    }

    #[test]
    fn test_parse_https_url_with_username() {
        let url = "https://user@bitbucket.org/myworkspace/myrepo.git";
        let result = parse_remote_url(url);
        assert_eq!(
            result,
            Some(("myworkspace".to_string(), "myrepo".to_string()))
        );
    }
}
