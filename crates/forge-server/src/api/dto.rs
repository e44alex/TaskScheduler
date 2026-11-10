//! HTTP request/response shapes. Kept separate from domain types so the wire format can evolve
//! independently.

use chrono::{
    DateTime,
    Utc,
};
use forge_application::job_manager::NewJob;
use forge_domain::{
    Job,
    JobPriority,
};
use serde::{
    Deserialize,
    Serialize,
};
use uuid::Uuid;

#[derive(Debug, Deserialize)]
pub struct SubmitJobRequest {
    #[serde(rename = "type")]
    pub job_type: String,
    pub payload: serde_json::Value,
    #[serde(default)]
    pub priority: PriorityDto,
    #[serde(default)]
    pub max_retries: u32,
    pub scheduled_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Default, Clone, Copy, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PriorityDto {
    Low,
    #[default]
    Normal,
    High,
    Critical,
}

impl From<PriorityDto> for JobPriority {
    fn from(dto: PriorityDto) -> Self {
        match dto {
            PriorityDto::Low => Self::Low,
            PriorityDto::Normal => Self::Normal,
            PriorityDto::High => Self::High,
            PriorityDto::Critical => Self::Critical,
        }
    }
}

impl From<SubmitJobRequest> for NewJob {
    fn from(req: SubmitJobRequest) -> Self {
        Self {
            job_type: req.job_type,
            // Domain payload is still `String`; spec wants `serde_json::Value`.
            payload: req.payload.to_string(),
            priority: req.priority.into(),
            max_retries: req.max_retries,
            scheduled_at: req.scheduled_at,
        }
    }
}

#[derive(Debug, Deserialize)]
pub struct ListJobsQuery {
    pub limit: Option<u32>,
    #[serde(default)]
    pub offset: u32,
}

#[derive(Debug, Serialize)]
pub struct SubmitJobResponse {
    pub id: Uuid,
    pub status: &'static str,
    pub created_at: DateTime<Utc>,
}

impl From<&Job> for SubmitJobResponse {
    fn from(job: &Job) -> Self {
        Self {
            id: job.id,
            status: job.status.as_str(),
            created_at: job.created_at,
        }
    }
}

#[derive(Debug, Serialize)]
pub struct JobResponse {
    pub id: Uuid,
    #[serde(rename = "type")]
    pub job_type: String,
    pub status: &'static str,
    pub attempts: u32,
    pub max_retries: u32,
    pub created_at: DateTime<Utc>,
    pub scheduled_at: DateTime<Utc>,
    pub started_at: Option<DateTime<Utc>>,
    pub completed_at: Option<DateTime<Utc>>,
    pub last_error: Option<String>,
}

impl From<&Job> for JobResponse {
    fn from(job: &Job) -> Self {
        Self {
            id: job.id,
            job_type: job.job_type.clone(),
            status: job.status.as_str(),
            attempts: job.attempts,
            max_retries: job.max_retries,
            created_at: job.created_at,
            scheduled_at: job.scheduled_at,
            started_at: job.started_at,
            completed_at: job.completed_at,
            last_error: job.last_error.clone(),
        }
    }
}
