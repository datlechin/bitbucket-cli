use super::{Links, User};
use serde::{Deserialize, Serialize};

/// Bitbucket repository
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Repository {
    #[serde(rename = "type")]
    pub repo_type: Option<String>,
    pub uuid: Option<String>,
    pub full_name: Option<String>,
    pub name: Option<String>,
    pub slug: Option<String>,
    pub description: Option<String>,
    pub scm: Option<String>,
    pub website: Option<String>,
    pub owner: Option<User>,
    pub workspace: Option<Workspace>,
    pub is_private: Option<bool>,
    pub project: Option<Project>,
    pub fork_policy: Option<String>,
    pub created_on: Option<String>,
    pub updated_on: Option<String>,
    pub size: Option<u64>,
    pub language: Option<String>,
    pub has_issues: Option<bool>,
    pub has_wiki: Option<bool>,
    pub mainbranch: Option<Branch>,
    pub links: Option<Links>,
    pub parent: Option<Box<Repository>>,
}

impl Repository {
    /// Get the full name (workspace/repo)
    pub fn full_name(&self) -> String {
        self.full_name
            .clone()
            .unwrap_or_else(|| "unknown/unknown".to_string())
    }

    /// Get the clone URL for HTTPS
    pub fn clone_url_https(&self) -> Option<String> {
        self.links
            .as_ref()?
            .clone
            .as_ref()?
            .iter()
            .find(|l| l.name == "https")
            .map(|l| l.href.clone())
    }

    /// Get the clone URL for SSH
    pub fn clone_url_ssh(&self) -> Option<String> {
        self.links
            .as_ref()?
            .clone
            .as_ref()?
            .iter()
            .find(|l| l.name == "ssh")
            .map(|l| l.href.clone())
    }
}

/// Repository creation request
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CreateRepository {
    pub scm: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_private: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fork_policy: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub has_issues: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub has_wiki: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub project: Option<ProjectRef>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mainbranch: Option<BranchRef>,
}

/// Fork repository request
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ForkRepository {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub workspace: Option<WorkspaceRef>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_private: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub project: Option<ProjectRef>,
}

/// Workspace
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Workspace {
    #[serde(rename = "type")]
    pub workspace_type: Option<String>,
    pub uuid: Option<String>,
    pub name: Option<String>,
    pub slug: Option<String>,
    pub is_private: Option<bool>,
    pub links: Option<Links>,
    pub created_on: Option<String>,
}

/// Workspace reference for requests
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkspaceRef {
    pub slug: String,
}

/// Project
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Project {
    #[serde(rename = "type")]
    pub project_type: Option<String>,
    pub uuid: Option<String>,
    pub key: Option<String>,
    pub name: Option<String>,
    pub description: Option<String>,
    pub is_private: Option<bool>,
    pub owner: Option<User>,
    pub workspace: Option<Workspace>,
    pub created_on: Option<String>,
    pub updated_on: Option<String>,
    pub has_publicly_visible_repos: Option<bool>,
    pub links: Option<Links>,
}

/// Project reference for requests
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectRef {
    pub key: String,
}

/// Branch summary
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Branch {
    #[serde(rename = "type")]
    pub branch_type: Option<String>,
    pub name: Option<String>,
    pub target: Option<Box<super::Commit>>,
    pub links: Option<Links>,
    pub default_merge_strategy: Option<String>,
    pub merge_strategies: Option<Vec<String>>,
}

/// Branch reference for requests
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BranchRef {
    pub name: String,
}

/// Repository environment
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Environment {
    #[serde(rename = "type")]
    pub env_type: Option<String>,
    pub uuid: Option<String>,
    pub name: Option<String>,
    pub slug: Option<String>,
    pub rank: Option<u32>,
    pub environment_type: Option<EnvironmentType>,
    pub deployment_gate_enabled: Option<bool>,
    pub lock: Option<EnvironmentLock>,
    pub restrictions: Option<EnvironmentRestrictions>,
    pub hidden: Option<bool>,
    pub category: Option<EnvironmentCategory>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EnvironmentType {
    pub name: Option<String>,
    pub rank: Option<u32>,
    #[serde(rename = "type")]
    pub env_type: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EnvironmentLock {
    pub name: Option<String>,
    #[serde(rename = "type")]
    pub lock_type: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EnvironmentRestrictions {
    pub admin_only: Option<bool>,
    #[serde(rename = "type")]
    pub restrictions_type: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EnvironmentCategory {
    pub name: Option<String>,
}

/// Deploy Key
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeployKey {
    pub id: Option<u64>,
    pub key: Option<String>,
    pub label: Option<String>,
    #[serde(rename = "type")]
    pub key_type: Option<String>,
    pub created_on: Option<String>,
    pub repository: Option<Box<Repository>>,
    pub links: Option<Links>,
    pub last_used: Option<String>,
    pub comment: Option<String>,
    pub added_on: Option<String>,
    pub owner: Option<User>,
}

/// Repository variable (for pipelines)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RepositoryVariable {
    #[serde(rename = "type")]
    pub var_type: Option<String>,
    pub uuid: Option<String>,
    pub key: Option<String>,
    pub value: Option<String>,
    pub secured: Option<bool>,
}

/// Default reviewers
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DefaultReviewer {
    #[serde(rename = "type")]
    pub reviewer_type: Option<String>,
    pub user: User,
    pub reviewer_type_detail: Option<String>,
}
