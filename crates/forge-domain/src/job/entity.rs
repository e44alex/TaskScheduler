use super::{
    JobPriority,
    JobStatus,
};
use chrono::{
    DateTime,
    Utc,
};
use uuid::Uuid;

/// One unit of work submitted for asynchronous execution.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Job {
    pub id: Uuid,
    pub job_type: String,
    pub payload: serde_json::Value,

    pub status: JobStatus,
    pub priority: JobPriority,

    pub attempts: u32,
    pub max_retries: u32,

    pub created_at: DateTime<Utc>,
    pub scheduled_at: DateTime<Utc>,
    pub started_at: Option<DateTime<Utc>>,
    pub completed_at: Option<DateTime<Utc>>,

    pub last_error: Option<String>,
}
