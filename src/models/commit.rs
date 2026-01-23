use super::{Links, User};
use serde::{Deserialize, Serialize};

/// Commit
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Commit {
    #[serde(rename = "type")]
    pub commit_type: Option<String>,
    pub hash: Option<String>,
    pub date: Option<String>,
    pub message: Option<String>,
    pub author: Option<CommitAuthor>,
    pub summary: Option<CommitSummary>,
    pub parents: Option<Vec<CommitRef>>,
    pub repository: Option<CommitRepositoryRef>,
    pub participants: Option<Vec<super::Participant>>,
    pub links: Option<Links>,
}

/// Repository reference for commits (to avoid circular dependency)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CommitRepositoryRef {
    #[serde(rename = "type")]
    pub repo_type: Option<String>,
    pub uuid: Option<String>,
    pub full_name: Option<String>,
    pub name: Option<String>,
    pub links: Option<Links>,
}

impl Commit {
    /// Get short hash (7 characters)
    pub fn short_hash(&self) -> String {
        self.hash
            .as_ref()
            .map(|h| h.chars().take(7).collect())
            .unwrap_or_default()
    }

    /// Get the first line of the commit message
    pub fn subject(&self) -> String {
        self.message
            .as_ref()
            .and_then(|m| m.lines().next())
            .unwrap_or("")
            .to_string()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CommitAuthor {
    pub raw: Option<String>,
    #[serde(rename = "type")]
    pub author_type: Option<String>,
    pub user: Option<User>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CommitSummary {
    pub raw: Option<String>,
    pub markup: Option<String>,
    pub html: Option<String>,
}

/// Commit status (build status)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CommitStatus {
    #[serde(rename = "type")]
    pub status_type: Option<String>,
    pub uuid: Option<String>,
    pub key: Option<String>,
    pub refname: Option<String>,
    pub url: Option<String>,
    pub state: Option<CommitStatusState>,
    pub name: Option<String>,
    pub description: Option<String>,
    pub created_on: Option<String>,
    pub updated_on: Option<String>,
    pub links: Option<Links>,
    pub commit: Option<CommitRef>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "UPPERCASE")]
pub enum CommitStatusState {
    Successful,
    Failed,
    Inprogress,
    Stopped,
}

impl std::fmt::Display for CommitStatusState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            CommitStatusState::Successful => write!(f, "SUCCESSFUL"),
            CommitStatusState::Failed => write!(f, "FAILED"),
            CommitStatusState::Inprogress => write!(f, "INPROGRESS"),
            CommitStatusState::Stopped => write!(f, "STOPPED"),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CommitRef {
    pub hash: Option<String>,
    #[serde(rename = "type")]
    pub commit_type: Option<String>,
    pub links: Option<Links>,
}

/// Create commit status request
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateCommitStatus {
    pub state: String,
    pub key: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub refname: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
}

/// Commit comment
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CommitComment {
    #[serde(rename = "type")]
    pub comment_type: Option<String>,
    pub id: Option<u64>,
    pub created_on: Option<String>,
    pub updated_on: Option<String>,
    pub content: Option<super::Content>,
    pub user: Option<User>,
    pub deleted: Option<bool>,
    #[serde(rename = "inline")]
    pub inline_comment: Option<CommitInlineComment>,
    pub links: Option<Links>,
    pub commit: Option<CommitRef>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CommitInlineComment {
    pub from: Option<u32>,
    pub to: Option<u32>,
    pub path: Option<String>,
}

/// File in commit (tree entry)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TreeEntry {
    #[serde(rename = "type")]
    pub entry_type: Option<String>,
    pub path: Option<String>,
    pub mimetype: Option<String>,
    pub size: Option<u64>,
    pub commit: Option<CommitRef>,
    pub attributes: Option<Vec<String>>,
    pub escaped_path: Option<String>,
    pub links: Option<Links>,
}

/// Source file content
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SourceFile {
    pub path: Option<String>,
    pub node: Option<String>,
    #[serde(rename = "type")]
    pub file_type: Option<String>,
    pub size: Option<u64>,
    pub mimetype: Option<String>,
    pub links: Option<Links>,
    pub commit: Option<CommitRef>,
    pub attributes: Option<Vec<String>>,
    pub escaped_path: Option<String>,
}

/// File history
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileHistory {
    pub path: Option<String>,
    pub commit: Option<CommitRef>,
    #[serde(rename = "type")]
    pub history_type: Option<String>,
    pub links: Option<Links>,
}
