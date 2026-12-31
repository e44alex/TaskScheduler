pub mod repository;

use crate::job_manager::repository::{
    JobRepository,
    Page,
    RepositoryError,
};
use chrono::{
    DateTime,
    Utc,
};
use forge_domain::{
    Job,
    JobPriority,
    JobStatus,
    job::transition::TransitionError,
};
use std::sync::Arc;
use uuid::Uuid;

const DEFAULT_LIST_LIMIT: u32 = 50;
const MAX_LIST_LIMIT: u32 = 100;

#[derive(Debug, thiserror::Error)]
pub enum JobServiceError {
    #[error("job {0} not found")]
    NotFound(Uuid),
    #[error(transparent)]
    InvalidTransition(#[from] TransitionError),
    #[error(transparent)]
    Repository(#[from] RepositoryError),
}

/// Submission command: what a client provides. The service assigns id, status and timestamps.
#[derive(Debug, Clone)]
pub struct NewJob {
    pub job_type: String,
    pub payload: serde_json::Value,
    pub priority: JobPriority,
    pub max_retries: u32,
    pub scheduled_at: Option<DateTime<Utc>>,
}

#[derive(Clone)]
pub struct JobService {
    repo: Arc<dyn JobRepository>,
}

impl JobService {
    pub fn new(repo: Arc<dyn JobRepository>) -> Self {
        Self { repo }
    }

    pub async fn submit(&self, new_job: NewJob) -> Result<Job, JobServiceError> {
        let now = Utc::now();
        let job = Job {
            id: Uuid::now_v7(),
            job_type: new_job.job_type,
            payload: new_job.payload,
            status: JobStatus::Pending,
            priority: new_job.priority,
            attempts: 0,
            max_retries: new_job.max_retries,
            created_at: now,
            scheduled_at: new_job.scheduled_at.unwrap_or(now),
            started_at: None,
            completed_at: None,
            last_error: None,
        };

        self.repo.insert(&job).await?;
        Ok(job)
    }

    pub async fn get(&self, id: Uuid) -> Result<Job, JobServiceError> {
        self.repo
            .find_by_id(id)
            .await?
            .ok_or(JobServiceError::NotFound(id))
    }

    pub async fn list(&self, limit: Option<u32>, offset: u32) -> Result<Vec<Job>, JobServiceError> {
        let limit = limit.unwrap_or(DEFAULT_LIST_LIMIT).min(MAX_LIST_LIMIT);
        Ok(self.repo.list(Page { limit, offset }).await?)
    }

    pub async fn cancel(&self, id: Uuid) -> Result<Job, JobServiceError> {
        let cancelled = self.get(id).await?.cancel()?;
        self.repo.update(&cancelled).await?;
        Ok(cancelled)
    }

    pub async fn retry(&self, id: Uuid) -> Result<Job, JobServiceError> {
        let retried = self.get(id).await?.retry(Utc::now())?;
        self.repo.update(&retried).await?;
        Ok(retried)
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use chrono::{
        DateTime,
        Duration,
        Utc,
    };
    use forge_domain::{
        JobPriority,
        JobStatus,
    };
    use uuid::Uuid;

    use super::{
        JobService,
        JobServiceError,
        MAX_LIST_LIMIT,
        NewJob,
    };
    use crate::test_util::{
        InMemoryJobRepository,
        job_with_status,
    };

    fn service(repo: &Arc<InMemoryJobRepository>) -> JobService {
        JobService::new(repo.clone())
    }

    fn new_job(scheduled_at: Option<DateTime<Utc>>) -> NewJob {
        NewJob {
            job_type: "document.generate".to_string(),
            payload: r#"{"document_id":"123"}"#.to_string().parse().unwrap(),
            priority: JobPriority::High,
            max_retries: 3,
            scheduled_at,
        }
    }

    #[tokio::test]
    async fn submit_persists_pending_job_with_request_fields() {
        let repo = Arc::new(InMemoryJobRepository::default());

        let job = service(&repo)
            .submit(new_job(None))
            .await
            .expect("submitted");

        assert_eq!(job.status, JobStatus::Pending);
        assert_eq!(job.job_type, "document.generate");
        assert_eq!(job.priority, JobPriority::High);
        assert_eq!(job.max_retries, 3);
        assert_eq!(job.attempts, 0);
        assert_eq!(repo.stored(job.id), Some(job));
    }

    #[tokio::test]
    async fn submit_schedules_immediately_when_no_time_given() {
        let repo = Arc::new(InMemoryJobRepository::default());

        let job = service(&repo)
            .submit(new_job(None))
            .await
            .expect("submitted");

        assert_eq!(job.scheduled_at, job.created_at);
    }

    #[tokio::test]
    async fn submit_keeps_requested_schedule_time() {
        let repo = Arc::new(InMemoryJobRepository::default());
        let later = Utc::now() + Duration::hours(1);

        let job = service(&repo)
            .submit(new_job(Some(later)))
            .await
            .expect("submitted");

        assert_eq!(job.scheduled_at, later);
    }

    #[tokio::test]
    async fn get_returns_not_found_for_missing_id() {
        let repo = Arc::new(InMemoryJobRepository::default());
        let id = Uuid::now_v7();

        let result = service(&repo).get(id).await;

        assert!(matches!(result, Err(JobServiceError::NotFound(missing)) if missing == id));
    }

    #[tokio::test]
    async fn list_uses_default_limit_and_clamps_to_max() {
        let jobs = (0..MAX_LIST_LIMIT + 20).map(|_| job_with_status(JobStatus::Pending));
        let repo = Arc::new(InMemoryJobRepository::with_jobs(jobs));
        let service = service(&repo);

        let default_page = service.list(None, 0).await.expect("listed");
        let clamped_page = service.list(Some(1_000), 0).await.expect("listed");

        assert_eq!(default_page.len(), 50);
        assert_eq!(clamped_page.len(), MAX_LIST_LIMIT as usize);
    }

    #[tokio::test]
    async fn cancel_pending_job_persists_cancelled_status() {
        let job = job_with_status(JobStatus::Pending);
        let repo = Arc::new(InMemoryJobRepository::with_jobs([job.clone()]));

        let cancelled = service(&repo).cancel(job.id).await.expect("cancelled");

        assert_eq!(cancelled.status, JobStatus::Cancelled);
        assert_eq!(repo.stored(job.id), Some(cancelled));
    }

    #[tokio::test]
    async fn cancel_completed_job_is_rejected_and_left_unchanged() {
        let job = job_with_status(JobStatus::Completed);
        let repo = Arc::new(InMemoryJobRepository::with_jobs([job.clone()]));

        let result = service(&repo).cancel(job.id).await;

        assert!(matches!(result, Err(JobServiceError::InvalidTransition(_))));
        assert_eq!(repo.stored(job.id), Some(job));
    }

    #[tokio::test]
    async fn retry_failed_job_persists_retrying_status() {
        let job = job_with_status(JobStatus::Failed);
        let repo = Arc::new(InMemoryJobRepository::with_jobs([job.clone()]));

        let retried = service(&repo).retry(job.id).await.expect("retried");

        assert_eq!(retried.status, JobStatus::Retrying);
        assert_eq!(retried.id, job.id);
        assert_eq!(repo.stored(job.id), Some(retried));
    }

    #[tokio::test]
    async fn retry_pending_job_is_rejected() {
        let job = job_with_status(JobStatus::Pending);
        let repo = Arc::new(InMemoryJobRepository::with_jobs([job.clone()]));

        let result = service(&repo).retry(job.id).await;

        assert!(matches!(result, Err(JobServiceError::InvalidTransition(_))));
    }

    #[tokio::test]
    async fn retry_missing_job_returns_not_found() {
        let repo = Arc::new(InMemoryJobRepository::default());

        let result = service(&repo).retry(Uuid::now_v7()).await;

        assert!(matches!(result, Err(JobServiceError::NotFound(_))));
    }
}
