use super::{Links, User};
use serde::{Deserialize, Serialize};

/// Snippet (similar to GitHub Gist)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Snippet {
    #[serde(rename = "type")]
    pub snippet_type: Option<String>,
    pub id: Option<String>,
    pub title: Option<String>,
    pub scm: Option<String>,
    pub created_on: Option<String>,
    pub updated_on: Option<String>,
    pub owner: Option<User>,
    pub creator: Option<User>,
    pub is_private: Option<bool>,
    pub links: Option<Links>,
}

/// Create snippet request
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateSnippet {
    pub title: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scm: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_private: Option<bool>,
}

/// Snippet comment
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SnippetComment {
    #[serde(rename = "type")]
    pub comment_type: Option<String>,
    pub id: Option<u64>,
    pub created_on: Option<String>,
    pub updated_on: Option<String>,
    pub content: Option<super::Content>,
    pub user: Option<User>,
    pub deleted: Option<bool>,
    pub parent: Option<Box<SnippetComment>>,
    pub links: Option<Links>,
    pub snippet: Option<SnippetRef>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SnippetRef {
    pub id: Option<String>,
    pub title: Option<String>,
    pub links: Option<Links>,
}

/// Snippet commit
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SnippetCommit {
    pub hash: Option<String>,
    pub date: Option<String>,
    pub message: Option<String>,
    pub author: Option<super::CommitAuthor>,
    pub links: Option<Links>,
    pub snippet: Option<SnippetRef>,
}

/// Snippet file
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SnippetFile {
    pub path: Option<String>,
    #[serde(rename = "type")]
    pub file_type: Option<String>,
    pub links: Option<Links>,
}

/// Snippet watcher
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SnippetWatcher {
    #[serde(rename = "type")]
    pub watcher_type: Option<String>,
    pub user: Option<User>,
    pub snippet: Option<SnippetRef>,
}
