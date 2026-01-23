use super::{Content, Links, Rendered, User};
use serde::{Deserialize, Serialize};

/// Issue state
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum IssueState {
    New,
    Open,
    Resolved,
    OnHold,
    Invalid,
    Duplicate,
    Wontfix,
    Closed,
}

impl std::fmt::Display for IssueState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            IssueState::New => write!(f, "new"),
            IssueState::Open => write!(f, "open"),
            IssueState::Resolved => write!(f, "resolved"),
            IssueState::OnHold => write!(f, "on hold"),
            IssueState::Invalid => write!(f, "invalid"),
            IssueState::Duplicate => write!(f, "duplicate"),
            IssueState::Wontfix => write!(f, "wontfix"),
            IssueState::Closed => write!(f, "closed"),
        }
    }
}

/// Issue priority
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum IssuePriority {
    Trivial,
    Minor,
    Major,
    Critical,
    Blocker,
}

impl std::fmt::Display for IssuePriority {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            IssuePriority::Trivial => write!(f, "trivial"),
            IssuePriority::Minor => write!(f, "minor"),
            IssuePriority::Major => write!(f, "major"),
            IssuePriority::Critical => write!(f, "critical"),
            IssuePriority::Blocker => write!(f, "blocker"),
        }
    }
}

/// Issue kind
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum IssueKind {
    Bug,
    Enhancement,
    Proposal,
    Task,
}

impl std::fmt::Display for IssueKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            IssueKind::Bug => write!(f, "bug"),
            IssueKind::Enhancement => write!(f, "enhancement"),
            IssueKind::Proposal => write!(f, "proposal"),
            IssueKind::Task => write!(f, "task"),
        }
    }
}

/// Issue
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Issue {
    #[serde(rename = "type")]
    pub issue_type: Option<String>,
    pub id: Option<u64>,
    pub title: Option<String>,
    pub content: Option<Rendered>,
    pub reporter: Option<User>,
    pub assignee: Option<User>,
    pub state: Option<IssueState>,
    pub priority: Option<IssuePriority>,
    pub kind: Option<IssueKind>,
    pub milestone: Option<Milestone>,
    pub component: Option<Component>,
    pub version: Option<Version>,
    pub votes: Option<u32>,
    pub watches: Option<u32>,
    pub created_on: Option<String>,
    pub updated_on: Option<String>,
    pub edited_on: Option<String>,
    pub links: Option<Links>,
    pub repository: Option<Box<super::Repository>>,
}

impl Issue {
    /// Get issue number
    pub fn number(&self) -> u64 {
        self.id.unwrap_or(0)
    }

    /// Get state string
    pub fn state_str(&self) -> String {
        self.state
            .as_ref()
            .map(|s| s.to_string())
            .unwrap_or_else(|| "unknown".to_string())
    }
}

/// Create issue request
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateIssue {
    pub title: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub content: Option<Content>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub priority: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub assignee: Option<IssueUserRef>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub component: Option<ComponentRef>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub milestone: Option<MilestoneRef>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub version: Option<VersionRef>,
}

/// User reference for issue assignments
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IssueUserRef {
    pub uuid: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComponentRef {
    pub name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MilestoneRef {
    pub name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VersionRef {
    pub name: String,
}

/// Update issue request
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct UpdateIssue {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub content: Option<Content>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub state: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub priority: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub assignee: Option<IssueUserRef>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub component: Option<ComponentRef>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub milestone: Option<MilestoneRef>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub version: Option<VersionRef>,
}

/// Issue comment
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IssueComment {
    #[serde(rename = "type")]
    pub comment_type: Option<String>,
    pub id: Option<u64>,
    pub created_on: Option<String>,
    pub updated_on: Option<String>,
    pub content: Option<Rendered>,
    pub user: Option<User>,
    pub links: Option<Links>,
    pub issue: Option<IssueRef>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IssueRef {
    pub id: Option<u64>,
    pub title: Option<String>,
    pub links: Option<Links>,
}

/// Create issue comment request
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateIssueComment {
    pub content: Content,
}

/// Issue change
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IssueChange {
    #[serde(rename = "type")]
    pub change_type: Option<String>,
    pub name: Option<ChangeField>,
    pub created_on: Option<String>,
    pub user: Option<User>,
    pub issue: Option<IssueRef>,
    pub changes: Option<IssueChanges>,
    pub message: Option<Rendered>,
    pub links: Option<Links>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChangeField {
    pub raw: Option<String>,
    pub markup: Option<String>,
    pub html: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IssueChanges {
    pub assignee: Option<FieldChange>,
    pub state: Option<FieldChange>,
    pub title: Option<FieldChange>,
    pub kind: Option<FieldChange>,
    pub milestone: Option<FieldChange>,
    pub component: Option<FieldChange>,
    pub priority: Option<FieldChange>,
    pub version: Option<FieldChange>,
    pub content: Option<FieldChange>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FieldChange {
    pub old: Option<String>,
    pub new: Option<String>,
}

/// Milestone
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Milestone {
    pub id: Option<u64>,
    pub name: Option<String>,
    pub links: Option<Links>,
}

/// Component
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Component {
    pub id: Option<u64>,
    pub name: Option<String>,
    pub links: Option<Links>,
}

/// Version
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Version {
    pub id: Option<u64>,
    pub name: Option<String>,
    pub links: Option<Links>,
}

/// Issue attachment
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IssueAttachment {
    #[serde(rename = "type")]
    pub attachment_type: Option<String>,
    pub name: Option<String>,
    pub links: Option<Links>,
}
