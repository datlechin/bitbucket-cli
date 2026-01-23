use super::{Links, User};
use serde::{Deserialize, Serialize};

/// Branch details
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BranchInfo {
    #[serde(rename = "type")]
    pub branch_type: Option<String>,
    pub name: Option<String>,
    pub target: Option<Box<super::Commit>>,
    pub links: Option<Links>,
    pub default_merge_strategy: Option<String>,
    pub merge_strategies: Option<Vec<String>>,
}

/// Create branch request
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateBranch {
    pub name: String,
    pub target: BranchTarget,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BranchTarget {
    pub hash: String,
}

/// Tag
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Tag {
    #[serde(rename = "type")]
    pub tag_type: Option<String>,
    pub name: Option<String>,
    pub target: Option<Box<super::Commit>>,
    pub message: Option<String>,
    pub tagger: Option<TagAuthor>,
    pub date: Option<String>,
    pub links: Option<Links>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TagAuthor {
    pub raw: Option<String>,
    #[serde(rename = "type")]
    pub author_type: Option<String>,
    pub user: Option<User>,
}

/// Create tag request
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateTag {
    pub name: String,
    pub target: BranchTarget,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
}

/// Branch restriction
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BranchRestriction {
    #[serde(rename = "type")]
    pub restriction_type: Option<String>,
    pub id: Option<u64>,
    pub kind: Option<String>,
    pub branch_match_kind: Option<String>,
    pub branch_type: Option<String>,
    pub pattern: Option<String>,
    pub users: Option<Vec<User>>,
    pub groups: Option<Vec<Group>>,
    pub value: Option<u32>,
    pub links: Option<Links>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Group {
    #[serde(rename = "type")]
    pub group_type: Option<String>,
    pub name: Option<String>,
    pub slug: Option<String>,
    pub full_slug: Option<String>,
    pub owner: Option<User>,
    pub workspace: Option<super::Workspace>,
    pub links: Option<Links>,
}

/// Create branch restriction request
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateBranchRestriction {
    pub kind: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub branch_match_kind: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub branch_type: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pattern: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub users: Option<Vec<BranchUserRef>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub groups: Option<Vec<GroupRef>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<u32>,
}

/// User reference for branch restrictions
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BranchUserRef {
    pub uuid: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GroupRef {
    pub slug: String,
}

/// Branching model
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BranchingModel {
    #[serde(rename = "type")]
    pub model_type: Option<String>,
    pub branch_types: Option<Vec<BranchTypeConfig>>,
    pub development: Option<BranchModelBranch>,
    pub production: Option<BranchModelBranch>,
    pub links: Option<Links>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BranchTypeConfig {
    pub kind: Option<String>,
    pub prefix: Option<String>,
    pub enabled: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BranchModelBranch {
    pub branch: Option<super::Branch>,
    pub name: Option<String>,
    pub use_mainbranch: Option<bool>,
    pub is_valid: Option<bool>,
}

/// Ref (branch or tag reference)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Ref {
    #[serde(rename = "type")]
    pub ref_type: Option<String>,
    pub name: Option<String>,
    pub links: Option<Links>,
    pub target: Option<Box<super::Commit>>,
}
