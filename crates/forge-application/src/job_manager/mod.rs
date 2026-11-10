pub mod repository;

use crate::job_manager::repository::{JobRepository, Page, RepositoryError};
use forge_domain::Job;
use forge_domain::job::transition::TransitionError;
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

#[derive(Clone)]
pub struct JobService {
    repo: Arc<dyn JobRepository>,
}

impl JobService {
    pub fn new(repo: Arc<dyn JobRepository>) -> Self {
        Self { repo }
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
}
