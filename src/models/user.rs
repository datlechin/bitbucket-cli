use super::Links;
use serde::{Deserialize, Serialize};

/// Bitbucket user/account
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct User {
    #[serde(rename = "type")]
    pub user_type: Option<String>,
    pub uuid: Option<String>,
    pub username: Option<String>,
    pub display_name: Option<String>,
    pub nickname: Option<String>,
    pub account_id: Option<String>,
    pub links: Option<Links>,
    pub created_on: Option<String>,
    pub is_staff: Option<bool>,
    pub account_status: Option<String>,
}

impl User {
    /// Get display name or username
    pub fn name(&self) -> String {
        self.display_name
            .clone()
            .or_else(|| self.nickname.clone())
            .or_else(|| self.username.clone())
            .unwrap_or_else(|| "Unknown".to_string())
    }
}

/// Current authenticated user with additional details
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CurrentUser {
    #[serde(flatten)]
    pub user: User,
    pub has_2fa_enabled: Option<bool>,
}

/// Team/Group
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Team {
    #[serde(rename = "type")]
    pub team_type: Option<String>,
    pub uuid: Option<String>,
    pub username: Option<String>,
    pub display_name: Option<String>,
    pub links: Option<Links>,
}

/// SSH Key
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SshKey {
    #[serde(rename = "type")]
    pub key_type: Option<String>,
    pub uuid: Option<String>,
    pub key: Option<String>,
    pub label: Option<String>,
    pub created_on: Option<String>,
    pub last_used: Option<String>,
    pub links: Option<Links>,
    pub owner: Option<User>,
    pub comment: Option<String>,
}

/// GPG Key
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GpgKey {
    pub key: Option<String>,
    pub owner: Option<User>,
}

/// Email
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Email {
    #[serde(rename = "type")]
    pub email_type: Option<String>,
    pub email: Option<String>,
    pub is_primary: Option<bool>,
    pub is_confirmed: Option<bool>,
    pub links: Option<Links>,
}

/// Permission
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Permission {
    #[serde(rename = "type")]
    pub permission_type: Option<String>,
    pub permission: Option<String>,
    pub user: Option<User>,
    pub repository: Option<super::Repository>,
}
