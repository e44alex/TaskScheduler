use async_trait::async_trait;
use chrono::{DateTime, Utc};
use forge_application::job_manager::repository::{JobRepository, Page, RepositoryError};
use forge_domain::Job;
use sqlx::PgPool;
use uuid::Uuid;

#[derive(sqlx::FromRow)]
pub(crate) struct JobRow {
    id: Uuid,
    job_type: String,
    payload: serde_json::Value,
    status: String,
    priority: i16,
    attempts: i32,
    max_retries: i32,
    created_at: DateTime<Utc>,
    scheduled_at: DateTime<Utc>,
    started_at: Option<DateTime<Utc>>,
    completed_at: Option<DateTime<Utc>>,
    last_error: Option<String>,
}

impl TryFrom<JobRow> for Job {
    type Error = ();

    fn try_from(value: JobRow) -> Result<Self, Self::Error> {
        todo!()
    }
}

// forge-infrastructure/src/postgres/repository.rs
const SELECT_JOB: &str = "SELECT id, job_type, payload, status, priority, attempts, max_retries, \
                          created_at, scheduled_at, started_at, completed_at, last_error FROM jobs";

pub struct PgJobRepository {
    pool: PgPool,
}

impl PgJobRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl JobRepository for PgJobRepository {
    async fn insert(&self, job: &Job) -> Result<(), RepositoryError> {
        todo!()
    }

    async fn find_by_id(&self, id: Uuid) -> Result<Option<Job>, RepositoryError> {
        todo!()
    }

    async fn list(&self, page: Page) -> Result<Vec<Job>, RepositoryError> {
        todo!()
    }

    async fn update(&self, job: &Job) -> Result<(), RepositoryError> {
        todo!()
    }
}
