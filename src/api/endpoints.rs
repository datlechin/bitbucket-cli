//! API endpoint constants and helpers

/// API version
pub const API_VERSION: &str = "2.0";

/// Base URL for Bitbucket Cloud
pub const BITBUCKET_CLOUD_URL: &str = "https://api.bitbucket.org/2.0";

/// OAuth2 endpoints
pub mod oauth {
    pub const AUTHORIZE_URL: &str = "https://bitbucket.org/site/oauth2/authorize";
    pub const TOKEN_URL: &str = "https://bitbucket.org/site/oauth2/access_token";
    pub const DEVICE_CODE_URL: &str = "https://bitbucket.org/site/oauth2/device/code";
    pub const DEVICE_VERIFY_URL: &str = "https://bitbucket.org/site/oauth2/device/verify";
}

/// Build an endpoint path
pub fn endpoint(parts: &[&str]) -> String {
    format!("/{}", parts.join("/"))
}

/// Repository endpoints
pub mod repo {
    pub fn base(workspace: &str, repo: &str) -> String {
        format!("/repositories/{}/{}", workspace, repo)
    }

    pub fn pullrequests(workspace: &str, repo: &str) -> String {
        format!("/repositories/{}/{}/pullrequests", workspace, repo)
    }

    pub fn pullrequest(workspace: &str, repo: &str, id: u64) -> String {
        format!("/repositories/{}/{}/pullrequests/{}", workspace, repo, id)
    }

    pub fn branches(workspace: &str, repo: &str) -> String {
        format!("/repositories/{}/{}/refs/branches", workspace, repo)
    }

    pub fn tags(workspace: &str, repo: &str) -> String {
        format!("/repositories/{}/{}/refs/tags", workspace, repo)
    }

    pub fn commits(workspace: &str, repo: &str) -> String {
        format!("/repositories/{}/{}/commits", workspace, repo)
    }

    pub fn commit(workspace: &str, repo: &str, hash: &str) -> String {
        format!("/repositories/{}/{}/commit/{}", workspace, repo, hash)
    }

    pub fn issues(workspace: &str, repo: &str) -> String {
        format!("/repositories/{}/{}/issues", workspace, repo)
    }

    pub fn issue(workspace: &str, repo: &str, id: u64) -> String {
        format!("/repositories/{}/{}/issues/{}", workspace, repo, id)
    }

    pub fn pipelines(workspace: &str, repo: &str) -> String {
        format!("/repositories/{}/{}/pipelines", workspace, repo)
    }

    pub fn pipeline(workspace: &str, repo: &str, uuid: &str) -> String {
        format!("/repositories/{}/{}/pipelines/{}", workspace, repo, uuid)
    }

    pub fn webhooks(workspace: &str, repo: &str) -> String {
        format!("/repositories/{}/{}/hooks", workspace, repo)
    }

    pub fn downloads(workspace: &str, repo: &str) -> String {
        format!("/repositories/{}/{}/downloads", workspace, repo)
    }

    pub fn source(workspace: &str, repo: &str, commit: &str, path: &str) -> String {
        format!(
            "/repositories/{}/{}/src/{}/{}",
            workspace, repo, commit, path
        )
    }
}

/// Workspace endpoints
pub mod workspace {
    pub fn base(workspace: &str) -> String {
        format!("/workspaces/{}", workspace)
    }

    pub fn projects(workspace: &str) -> String {
        format!("/workspaces/{}/projects", workspace)
    }

    pub fn project(workspace: &str, key: &str) -> String {
        format!("/workspaces/{}/projects/{}", workspace, key)
    }

    pub fn members(workspace: &str) -> String {
        format!("/workspaces/{}/members", workspace)
    }

    pub fn hooks(workspace: &str) -> String {
        format!("/workspaces/{}/hooks", workspace)
    }

    pub fn search(workspace: &str) -> String {
        format!("/workspaces/{}/search/code", workspace)
    }
}

/// User endpoints
pub mod user {
    pub const CURRENT: &str = "/user";
    pub const EMAILS: &str = "/user/emails";
    pub const SSH_KEYS: &str = "/user/ssh-keys";
    pub const PERMISSIONS: &str = "/user/permissions";
}

/// Snippet endpoints
pub mod snippet {
    pub fn list(workspace: &str) -> String {
        format!("/snippets/{}", workspace)
    }

    pub fn get(workspace: &str, id: &str) -> String {
        format!("/snippets/{}/{}", workspace, id)
    }
}
