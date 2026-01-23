use super::Links;
use serde::{Deserialize, Serialize};

/// Webhook subscription
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Webhook {
    #[serde(rename = "type")]
    pub webhook_type: Option<String>,
    pub uuid: Option<String>,
    pub url: Option<String>,
    pub description: Option<String>,
    pub subject_type: Option<String>,
    pub subject: Option<WebhookSubject>,
    pub active: Option<bool>,
    pub created_at: Option<String>,
    pub events: Option<Vec<String>>,
    pub links: Option<Links>,
    pub secret: Option<String>,
    pub secret_set: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WebhookSubject {
    #[serde(rename = "type")]
    pub subject_type: Option<String>,
    pub uuid: Option<String>,
    pub name: Option<String>,
    pub full_name: Option<String>,
    pub links: Option<Links>,
}

/// Create webhook request
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateWebhook {
    pub url: String,
    pub description: String,
    pub active: bool,
    pub events: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub secret: Option<String>,
}

/// Update webhook request
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct UpdateWebhook {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub active: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub events: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub secret: Option<String>,
}

/// Hook event type
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HookEvent {
    pub event: Option<String>,
    pub category: Option<String>,
    pub label: Option<String>,
    pub description: Option<String>,
}

/// Subject types for webhooks
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SubjectTypes {
    pub repository: Option<SubjectTypeInfo>,
    pub workspace: Option<SubjectTypeInfo>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SubjectTypeInfo {
    pub links: Option<SubjectTypeLinks>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SubjectTypeLinks {
    pub events: Option<super::Link>,
}
