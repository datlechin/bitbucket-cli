use super::Links;
use serde::{Deserialize, Serialize};

/// Repository download (artifact)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Download {
    #[serde(rename = "type")]
    pub download_type: Option<String>,
    pub name: Option<String>,
    pub size: Option<u64>,
    pub created_on: Option<String>,
    pub user: Option<super::User>,
    pub links: Option<Links>,
    pub downloads: Option<u64>,
}

/// Pipeline artifact
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PipelineArtifact {
    #[serde(rename = "type")]
    pub artifact_type: Option<String>,
    pub name: Option<String>,
    pub size: Option<u64>,
    pub file_type: Option<String>,
    pub links: Option<Links>,
}

/// Report (code insights)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Report {
    #[serde(rename = "type")]
    pub report_type: Option<String>,
    pub uuid: Option<String>,
    pub title: Option<String>,
    pub details: Option<String>,
    pub external_id: Option<String>,
    pub reporter: Option<String>,
    pub link: Option<String>,
    pub remote_link_enabled: Option<bool>,
    pub logo_url: Option<String>,
    pub report_type_detail: Option<String>,
    pub result: Option<String>,
    pub data: Option<Vec<ReportData>>,
    pub created_on: Option<String>,
    pub updated_on: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReportData {
    #[serde(rename = "type")]
    pub data_type: Option<String>,
    pub title: Option<String>,
    pub value: Option<serde_json::Value>,
}

/// Create report request
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateReport {
    pub title: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub details: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub report_type: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reporter: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub link: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<Vec<ReportData>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub logo_url: Option<String>,
}

/// Report annotation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReportAnnotation {
    #[serde(rename = "type")]
    pub annotation_type: Option<String>,
    pub external_id: Option<String>,
    pub uuid: Option<String>,
    pub annotation_type_detail: Option<String>,
    pub result: Option<String>,
    pub summary: Option<String>,
    pub details: Option<String>,
    pub path: Option<String>,
    pub line: Option<u32>,
    pub severity: Option<String>,
    pub link: Option<String>,
    pub created_on: Option<String>,
    pub updated_on: Option<String>,
}

/// Create annotation request
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateAnnotation {
    pub external_id: String,
    pub annotation_type: String,
    pub summary: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub details: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub severity: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub line: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub link: Option<String>,
}
