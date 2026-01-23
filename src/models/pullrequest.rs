use super::{Branch, Content, Links, Participant, Rendered, Repository, User};
use serde::{Deserialize, Serialize};

/// Pull request state
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "UPPERCASE")]
pub enum PullRequestState {
    Open,
    Merged,
    Declined,
    Superseded,
}

impl std::fmt::Display for PullRequestState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            PullRequestState::Open => write!(f, "OPEN"),
            PullRequestState::Merged => write!(f, "MERGED"),
            PullRequestState::Declined => write!(f, "DECLINED"),
            PullRequestState::Superseded => write!(f, "SUPERSEDED"),
        }
    }
}

/// Pull request
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PullRequest {
    #[serde(rename = "type")]
    pub pr_type: Option<String>,
    pub id: Option<u64>,
    pub title: Option<String>,
    pub description: Option<String>,
    pub rendered: Option<PullRequestRendered>,
    pub state: Option<PullRequestState>,
    pub author: Option<User>,
    pub source: Option<PullRequestEndpoint>,
    pub destination: Option<PullRequestEndpoint>,
    pub merge_commit: Option<super::Commit>,
    pub close_source_branch: Option<bool>,
    pub closed_by: Option<User>,
    pub reason: Option<String>,
    pub created_on: Option<String>,
    pub updated_on: Option<String>,
    pub reviewers: Option<Vec<User>>,
    pub participants: Option<Vec<Participant>>,
    pub links: Option<Links>,
    pub comment_count: Option<u32>,
    pub task_count: Option<u32>,
    pub summary: Option<Rendered>,
}

impl PullRequest {
    /// Get the PR number
    pub fn number(&self) -> u64 {
        self.id.unwrap_or(0)
    }

    /// Get the state as string
    pub fn state_str(&self) -> String {
        self.state
            .as_ref()
            .map(|s| s.to_string())
            .unwrap_or_else(|| "UNKNOWN".to_string())
    }

    /// Check if PR is open
    pub fn is_open(&self) -> bool {
        self.state == Some(PullRequestState::Open)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PullRequestRendered {
    pub title: Option<Rendered>,
    pub description: Option<Rendered>,
    pub reason: Option<Rendered>,
}

/// Pull request endpoint (source/destination)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PullRequestEndpoint {
    pub branch: Option<Branch>,
    pub commit: Option<super::Commit>,
    pub repository: Option<Repository>,
}

/// Create pull request request
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreatePullRequest {
    pub title: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    pub source: PullRequestBranchRef,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub destination: Option<PullRequestBranchRef>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reviewers: Option<Vec<PrUserRef>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub close_source_branch: Option<bool>,
}

/// Branch reference for PR creation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PullRequestBranchRef {
    pub branch: BranchName,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub repository: Option<RepositoryRef>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BranchName {
    pub name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RepositoryRef {
    pub full_name: String,
}

/// User reference for pull request reviewers
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PrUserRef {
    pub uuid: String,
}

/// Update pull request request
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct UpdatePullRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub destination: Option<PullRequestBranchRef>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reviewers: Option<Vec<PrUserRef>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub close_source_branch: Option<bool>,
}

/// Merge pull request request
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct MergePullRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub close_source_branch: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub merge_strategy: Option<String>,
}

/// Pull request comment
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PullRequestComment {
    #[serde(rename = "type")]
    pub comment_type: Option<String>,
    pub id: Option<u64>,
    pub created_on: Option<String>,
    pub updated_on: Option<String>,
    pub content: Option<Content>,
    pub user: Option<User>,
    pub deleted: Option<bool>,
    pub parent: Option<Box<PullRequestComment>>,
    #[serde(rename = "inline")]
    pub inline_comment: Option<InlineComment>,
    pub links: Option<Links>,
    pub pullrequest: Option<PullRequestRef>,
    pub pending: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PullRequestRef {
    pub id: Option<u64>,
    pub title: Option<String>,
    pub links: Option<Links>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InlineComment {
    pub from: Option<u32>,
    pub to: Option<u32>,
    pub path: Option<String>,
}

/// Create comment request
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateComment {
    pub content: Content,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parent: Option<ParentRef>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(rename = "inline")]
    pub inline_comment: Option<InlineComment>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ParentRef {
    pub id: u64,
}

/// Pull request activity
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PullRequestActivity {
    pub comment: Option<PullRequestComment>,
    pub pull_request: Option<PullRequest>,
    pub approval: Option<Approval>,
    pub update: Option<PullRequestUpdate>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Approval {
    pub date: Option<String>,
    pub user: Option<User>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PullRequestUpdate {
    pub date: Option<String>,
    pub author: Option<User>,
    pub changes: Option<serde_json::Value>,
    pub state: Option<PullRequestState>,
    pub reason: Option<String>,
}

/// Diff stat
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiffStat {
    pub status: Option<String>,
    pub old: Option<DiffFile>,
    pub new: Option<DiffFile>,
    pub lines_added: Option<u32>,
    pub lines_removed: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiffFile {
    pub path: Option<String>,
    pub escaped_path: Option<String>,
    #[serde(rename = "type")]
    pub file_type: Option<String>,
    pub links: Option<Links>,
}

/// Pull request task
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Task {
    pub id: Option<u64>,
    pub state: Option<String>,
    pub content: Option<Content>,
    pub creator: Option<User>,
    pub created_on: Option<String>,
    pub updated_on: Option<String>,
    pub links: Option<Links>,
    pub comment: Option<PullRequestComment>,
}
