use serde::{Deserialize, Serialize};

/// Paginated response from Bitbucket API
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Paginated<T> {
    pub size: Option<u32>,
    pub page: Option<u32>,
    pub pagelen: Option<u32>,
    pub next: Option<String>,
    pub previous: Option<String>,
    pub values: Vec<T>,
}

impl<T> Default for Paginated<T> {
    fn default() -> Self {
        Self {
            size: None,
            page: None,
            pagelen: None,
            next: None,
            previous: None,
            values: Vec::new(),
        }
    }
}

/// Links object commonly used in Bitbucket responses
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Links {
    #[serde(rename = "self")]
    pub self_link: Option<Link>,
    pub html: Option<Link>,
    pub avatar: Option<Link>,
    pub clone: Option<Vec<CloneLink>>,
    pub commits: Option<Link>,
    pub watchers: Option<Link>,
    pub branches: Option<Link>,
    pub tags: Option<Link>,
    pub forks: Option<Link>,
    pub downloads: Option<Link>,
    pub pullrequests: Option<Link>,
    pub issues: Option<Link>,
    pub source: Option<Link>,
    pub diff: Option<Link>,
    pub patch: Option<Link>,
    pub hooks: Option<Link>,
    pub approve: Option<Link>,
    pub statuses: Option<Link>,
    #[serde(rename = "decline")]
    pub decline: Option<Link>,
    pub merge: Option<Link>,
    pub comments: Option<Link>,
    pub activity: Option<Link>,
    pub diffstat: Option<Link>,
}

/// Single link
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Link {
    pub href: String,
    pub name: Option<String>,
}

/// Clone link with protocol
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CloneLink {
    pub href: String,
    pub name: String,
}

/// Error response from Bitbucket API
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ErrorResponse {
    #[serde(rename = "type")]
    pub error_type: Option<String>,
    pub error: Option<ErrorDetail>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ErrorDetail {
    pub message: String,
    pub detail: Option<String>,
    pub data: Option<serde_json::Value>,
}

/// Rendered content (e.g., for descriptions)
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Rendered {
    pub raw: Option<String>,
    pub markup: Option<String>,
    pub html: Option<String>,
}

/// Content with markup type
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Content {
    pub raw: Option<String>,
    pub markup: Option<String>,
    pub html: Option<String>,
}

impl Default for Content {
    fn default() -> Self {
        Self {
            raw: None,
            markup: Some("markdown".to_string()),
            html: None,
        }
    }
}

/// Participant in a pull request or issue
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Participant {
    #[serde(rename = "type")]
    pub participant_type: Option<String>,
    pub user: Option<super::User>,
    pub role: Option<String>,
    pub approved: Option<bool>,
    pub state: Option<String>,
    pub participated_on: Option<String>,
}
