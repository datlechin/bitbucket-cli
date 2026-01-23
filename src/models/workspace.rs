use super::{Links, User};
use serde::{Deserialize, Serialize};

/// Workspace details
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkspaceDetails {
    #[serde(rename = "type")]
    pub workspace_type: Option<String>,
    pub uuid: Option<String>,
    pub name: Option<String>,
    pub slug: Option<String>,
    pub is_private: Option<bool>,
    pub links: Option<Links>,
    pub created_on: Option<String>,
}

/// Workspace membership
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkspaceMembership {
    #[serde(rename = "type")]
    pub membership_type: Option<String>,
    pub user: Option<User>,
    pub workspace: Option<super::Workspace>,
    pub links: Option<Links>,
}

/// Project details
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectDetails {
    #[serde(rename = "type")]
    pub project_type: Option<String>,
    pub uuid: Option<String>,
    pub key: Option<String>,
    pub name: Option<String>,
    pub description: Option<String>,
    pub is_private: Option<bool>,
    pub owner: Option<User>,
    pub workspace: Option<super::Workspace>,
    pub created_on: Option<String>,
    pub updated_on: Option<String>,
    pub has_publicly_visible_repos: Option<bool>,
    pub links: Option<Links>,
}

/// Create project request
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateProject {
    pub name: String,
    pub key: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_private: Option<bool>,
}

/// Update project request
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct UpdateProject {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_private: Option<bool>,
}

/// Permission (workspace or project level)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkspacePermission {
    #[serde(rename = "type")]
    pub permission_type: Option<String>,
    pub permission: Option<String>,
    pub user: Option<User>,
    pub workspace: Option<super::Workspace>,
    pub links: Option<Links>,
    pub added_on: Option<String>,
    pub last_accessed: Option<String>,
}

/// Group permission
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GroupPermission {
    #[serde(rename = "type")]
    pub permission_type: Option<String>,
    pub group: Option<super::Group>,
    pub permission: Option<String>,
    pub links: Option<Links>,
}

/// Workspace hook
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkspaceHook {
    #[serde(rename = "type")]
    pub hook_type: Option<String>,
    pub uuid: Option<String>,
    pub url: Option<String>,
    pub description: Option<String>,
    pub subject_type: Option<String>,
    pub active: Option<bool>,
    pub created_at: Option<String>,
    pub events: Option<Vec<String>>,
    pub links: Option<Links>,
}

/// Create workspace hook request
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateWorkspaceHook {
    pub url: String,
    pub description: String,
    pub active: bool,
    pub events: Vec<String>,
}

/// Search result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchResult {
    pub size: Option<u32>,
    pub page: Option<u32>,
    pub pagelen: Option<u32>,
    pub query_substituted: Option<bool>,
    pub next: Option<String>,
    pub previous: Option<String>,
    pub values: Option<Vec<SearchResultItem>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchResultItem {
    #[serde(rename = "type")]
    pub result_type: Option<String>,
    pub content_match_count: Option<u32>,
    pub content_matches: Option<Vec<ContentMatch>>,
    pub path_matches: Option<Vec<PathMatch>>,
    pub file: Option<FileInfo>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContentMatch {
    pub lines: Option<Vec<MatchLine>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MatchLine {
    pub line: Option<u32>,
    pub segments: Option<Vec<MatchSegment>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MatchSegment {
    pub text: Option<String>,
    #[serde(rename = "match")]
    pub is_match: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PathMatch {
    pub text: Option<String>,
    #[serde(rename = "match")]
    pub is_match: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileInfo {
    pub path: Option<String>,
    #[serde(rename = "type")]
    pub file_type: Option<String>,
    pub links: Option<Links>,
}
