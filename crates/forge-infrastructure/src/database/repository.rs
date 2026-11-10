use async_trait::async_trait;
use forge_application::job_manager::repository::{
    JobRepository,
    Page,
    RepositoryError,
};
use forge_domain::Job;
use sqlx::PgPool;
use uuid::Uuid;

use super::{
    queries,
    row_mapping::{
        JobParams,
        JobRow,
    },
};

#[derive(Debug, thiserror::Error)]
#[error("job {0} does not exist")]
struct MissingJob(Uuid);

/// PostgreSQL-backed [`JobRepository`]. Cheap to clone: `PgPool` is reference-counted.
#[derive(Clone)]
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
        let params = JobParams::try_from(job).map_err(RepositoryError::new)?;

        sqlx::query(queries::INSERT_JOB)
            .bind(job.id)
            .bind(&job.job_type)
            .bind(params.payload)
            .bind(params.status)
            .bind(params.priority)
            .bind(params.attempts)
            .bind(params.max_retries)
            .bind(job.created_at)
            .bind(job.scheduled_at)
            .bind(job.started_at)
            .bind(job.completed_at)
            .bind(&job.last_error)
            .execute(&self.pool)
            .await
            .map_err(RepositoryError::new)?;

        Ok(())
    }

    async fn find_by_id(&self, id: Uuid) -> Result<Option<Job>, RepositoryError> {
        let row = sqlx::query_as::<_, JobRow>(queries::SELECT_JOB_BY_ID)
            .bind(id)
            .fetch_optional(&self.pool)
            .await
            .map_err(RepositoryError::new)?;

        row.map(Job::try_from)
            .transpose()
            .map_err(RepositoryError::new)
    }

    async fn list(&self, page: Page) -> Result<Vec<Job>, RepositoryError> {
        let rows = sqlx::query_as::<_, JobRow>(queries::LIST_JOBS)
            .bind(i64::from(page.limit))
            .bind(i64::from(page.offset))
            .fetch_all(&self.pool)
            .await
            .map_err(RepositoryError::new)?;

        rows.into_iter()
            .map(Job::try_from)
            .collect::<Result<_, _>>()
            .map_err(RepositoryError::new)
    }

    async fn update(&self, job: &Job) -> Result<(), RepositoryError> {
        let params = JobParams::try_from(job).map_err(RepositoryError::new)?;

        let result = sqlx::query(queries::UPDATE_JOB)
            .bind(job.id)
            .bind(params.status)
            .bind(params.attempts)
            .bind(job.scheduled_at)
            .bind(job.started_at)
            .bind(job.completed_at)
            .bind(&job.last_error)
            .execute(&self.pool)
            .await
            .map_err(RepositoryError::new)?;

        if result.rows_affected() == 0 {
            return Err(RepositoryError::new(MissingJob(job.id)));
        }
        Ok(())
    }
}
