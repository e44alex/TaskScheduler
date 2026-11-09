use chrono::prelude::*;

pub struct Job {
    pub id: u32,
    pub job_type: String,
    pub payload: String,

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

pub enum JobStatus {
    Pending,
    Running,
    Retrying,
    Completed,
    Failed,
    Cancelled,
}

pub enum JobPriority {
    Low,
    Normal,
    High,
    Critical,
}

pub struct RetryPolicy {
    pub max_retries: u32,
    pub initial_delay: u32,
    pub max_delay: u32,
    pub multiplier: f64,
    pub jitter: bool,
}
