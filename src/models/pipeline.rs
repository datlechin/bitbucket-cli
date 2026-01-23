use super::{Commit, Links, Repository, User};
use serde::{Deserialize, Serialize};

/// Pipeline state
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct PipelineState {
    pub name: Option<String>,
    #[serde(rename = "type")]
    pub state_type: Option<String>,
    pub result: Option<PipelineResult>,
    pub stage: Option<PipelineStage>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct PipelineResult {
    pub name: Option<String>,
    #[serde(rename = "type")]
    pub result_type: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct PipelineStage {
    pub name: Option<String>,
    #[serde(rename = "type")]
    pub stage_type: Option<String>,
}

/// Pipeline
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Pipeline {
    #[serde(rename = "type")]
    pub pipeline_type: Option<String>,
    pub uuid: Option<String>,
    pub build_number: Option<u64>,
    pub creator: Option<User>,
    pub repository: Option<Repository>,
    pub target: Option<PipelineTarget>,
    pub trigger: Option<PipelineTrigger>,
    pub state: Option<PipelineState>,
    pub created_on: Option<String>,
    pub completed_on: Option<String>,
    pub build_seconds_used: Option<u64>,
    pub run_number: Option<u64>,
    pub duration_in_seconds: Option<u64>,
    pub links: Option<Links>,
    pub has_variables: Option<bool>,
    pub configuration_sources: Option<Vec<ConfigurationSource>>,
}

impl Pipeline {
    /// Get the build number
    pub fn number(&self) -> u64 {
        self.build_number.unwrap_or(0)
    }

    /// Get state name
    pub fn state_name(&self) -> String {
        self.state
            .as_ref()
            .and_then(|s| s.name.clone())
            .unwrap_or_else(|| "UNKNOWN".to_string())
    }

    /// Get result name
    pub fn result_name(&self) -> String {
        self.state
            .as_ref()
            .and_then(|s| s.result.as_ref())
            .and_then(|r| r.name.clone())
            .unwrap_or_else(|| "N/A".to_string())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PipelineTarget {
    #[serde(rename = "type")]
    pub target_type: Option<String>,
    pub ref_type: Option<String>,
    pub ref_name: Option<String>,
    pub selector: Option<PipelineSelector>,
    pub commit: Option<Commit>,
    pub source: Option<String>,
    pub destination: Option<String>,
    pub destination_commit: Option<Commit>,
    pub pull_request: Option<PipelinePullRequestRef>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PipelinePullRequestRef {
    pub id: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PipelineSelector {
    #[serde(rename = "type")]
    pub selector_type: Option<String>,
    pub pattern: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PipelineTrigger {
    #[serde(rename = "type")]
    pub trigger_type: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConfigurationSource {
    pub source: Option<String>,
    pub uri: Option<String>,
}

/// Trigger pipeline request
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TriggerPipeline {
    pub target: TriggerPipelineTarget,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub variables: Option<Vec<PipelineVariable>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TriggerPipelineTarget {
    pub ref_type: String,
    pub ref_name: String,
    #[serde(rename = "type")]
    pub target_type: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub selector: Option<TriggerPipelineSelector>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TriggerPipelineSelector {
    #[serde(rename = "type")]
    pub selector_type: String,
    pub pattern: String,
}

/// Pipeline variable
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PipelineVariable {
    pub key: String,
    pub value: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub secured: Option<bool>,
}

/// Pipeline step
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PipelineStep {
    #[serde(rename = "type")]
    pub step_type: Option<String>,
    pub uuid: Option<String>,
    pub name: Option<String>,
    pub started_on: Option<String>,
    pub completed_on: Option<String>,
    pub state: Option<PipelineStepState>,
    pub image: Option<PipelineImage>,
    pub setup_commands: Option<Vec<PipelineCommand>>,
    pub script_commands: Option<Vec<PipelineCommand>>,
    pub teardown_commands: Option<Vec<PipelineCommand>>,
    pub run_number: Option<u64>,
    pub max_time: Option<u64>,
    pub build_seconds_used: Option<u64>,
    pub duration_in_seconds: Option<u64>,
    pub links: Option<Links>,
}

impl PipelineStep {
    /// Get state name
    pub fn state_name(&self) -> String {
        self.state
            .as_ref()
            .and_then(|s| s.name.clone())
            .unwrap_or_else(|| "UNKNOWN".to_string())
    }

    /// Get result name
    pub fn result_name(&self) -> String {
        self.state
            .as_ref()
            .and_then(|s| s.result.as_ref())
            .and_then(|r| r.name.clone())
            .unwrap_or_else(|| "N/A".to_string())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PipelineStepState {
    pub name: Option<String>,
    #[serde(rename = "type")]
    pub state_type: Option<String>,
    pub result: Option<PipelineResult>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PipelineImage {
    pub name: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PipelineCommand {
    pub name: Option<String>,
    pub action: Option<String>,
    pub command: Option<String>,
    pub log_range: Option<LogRange>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LogRange {
    pub first_byte_position: Option<u64>,
    pub byte_count: Option<u64>,
}

/// Pipeline configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PipelineConfig {
    #[serde(rename = "type")]
    pub config_type: Option<String>,
    pub enabled: Option<bool>,
    pub repository: Option<Repository>,
}

/// Update pipeline config request
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdatePipelineConfig {
    pub enabled: bool,
}

/// Pipeline schedule
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PipelineSchedule {
    #[serde(rename = "type")]
    pub schedule_type: Option<String>,
    pub uuid: Option<String>,
    pub enabled: Option<bool>,
    pub target: Option<PipelineScheduleTarget>,
    pub selector: Option<PipelineSelector>,
    pub cron_pattern: Option<String>,
    pub created_on: Option<String>,
    pub updated_on: Option<String>,
    pub links: Option<Links>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PipelineScheduleTarget {
    pub ref_type: Option<String>,
    pub ref_name: Option<String>,
}

/// Create schedule request
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreatePipelineSchedule {
    pub enabled: bool,
    pub target: PipelineScheduleTarget,
    pub selector: PipelineSelector,
    pub cron_pattern: String,
}

/// Pipeline cache
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PipelineCache {
    #[serde(rename = "type")]
    pub cache_type: Option<String>,
    pub uuid: Option<String>,
    pub name: Option<String>,
    pub path: Option<String>,
    pub file_size_bytes: Option<u64>,
    pub created_on: Option<String>,
    pub pipeline_uuid: Option<String>,
    pub step_uuid: Option<String>,
    pub links: Option<Links>,
}

/// Known host
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PipelineKnownHost {
    #[serde(rename = "type")]
    pub host_type: Option<String>,
    pub uuid: Option<String>,
    pub hostname: Option<String>,
    pub public_key: Option<PipelinePublicKey>,
    pub links: Option<Links>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PipelinePublicKey {
    #[serde(rename = "type")]
    pub key_type: Option<String>,
    pub key: Option<String>,
    pub md5_fingerprint: Option<String>,
    pub sha256_fingerprint: Option<String>,
    pub key_algorithm: Option<String>,
}

/// SSH key pair for pipelines
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PipelineSshKeyPair {
    #[serde(rename = "type")]
    pub key_type: Option<String>,
    pub public_key: Option<String>,
    pub private_key: Option<String>,
}

/// Deployment
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Deployment {
    #[serde(rename = "type")]
    pub deployment_type: Option<String>,
    pub uuid: Option<String>,
    pub state: Option<DeploymentState>,
    pub environment: Option<super::Environment>,
    pub release: Option<DeploymentRelease>,
    pub links: Option<Links>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeploymentState {
    pub name: Option<String>,
    #[serde(rename = "type")]
    pub state_type: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeploymentRelease {
    #[serde(rename = "type")]
    pub release_type: Option<String>,
    pub uuid: Option<String>,
    pub key: Option<String>,
    pub name: Option<String>,
    pub url: Option<String>,
    pub commit: Option<Commit>,
    pub created_on: Option<String>,
    pub links: Option<Links>,
}
