//! Test doubles for application ports. Enabled for this crate's tests and via the `test-util`
//! feature.

use std::{
    cmp::Reverse,
    collections::HashMap,
    sync::{
        Mutex,
        MutexGuard,
    },
};

use async_trait::async_trait;
use chrono::{
    DateTime,
    Utc,
};
use forge_domain::{
    Job,
    JobPriority,
    JobStatus,
};
use uuid::Uuid;

use crate::job_manager::repository::{
    JobRepository,
    Page,
    RepositoryError,
};

/// `JobRepository` backed by a `HashMap`; lists newest first like the real one.
#[derive(Default)]
pub struct InMemoryJobRepository {
    jobs: Mutex<HashMap<Uuid, Job>>,
}

impl InMemoryJobRepository {
    pub fn with_jobs(jobs: impl IntoIterator<Item = Job>) -> Self {
        let jobs = jobs.into_iter().map(|job| (job.id, job)).collect();
        Self {
            jobs: Mutex::new(jobs),
        }
    }

    pub fn stored(&self, id: Uuid) -> Option<Job> {
        self.lock().get(&id).cloned()
    }

    fn lock(&self) -> MutexGuard<'_, HashMap<Uuid, Job>> {
        self.jobs
            .lock()
            .expect("in-memory repository lock poisoned")
    }
}

#[async_trait]
impl JobRepository for InMemoryJobRepository {
    async fn insert(&self, job: &Job) -> Result<(), RepositoryError> {
        self.lock().insert(job.id, job.clone());
        Ok(())
    }

    async fn find_by_id(&self, id: Uuid) -> Result<Option<Job>, RepositoryError> {
        Ok(self.stored(id))
    }

    async fn list(&self, page: Page) -> Result<Vec<Job>, RepositoryError> {
        let mut jobs: Vec<Job> = self.lock().values().cloned().collect();
        jobs.sort_by_key(|job| Reverse(job.created_at));

        Ok(jobs
            .into_iter()
            .skip(page.offset as usize)
            .take(page.limit as usize)
            .collect())
    }

    async fn update(&self, job: &Job) -> Result<(), RepositoryError> {
        self.lock().insert(job.id, job.clone());
        Ok(())
    }
}

/// Job fixture with a fresh id in the given status.
pub fn job_with_status(status: JobStatus) -> Job {
    let created_at = DateTime::<Utc>::UNIX_EPOCH;
    Job {
        id: Uuid::now_v7(),
        job_type: "test.job".to_string(),
        payload: "{}".to_string().parse().unwrap(),
        status,
        priority: JobPriority::Normal,
        attempts: 0,
        max_retries: 3,
        created_at,
        scheduled_at: created_at,
        started_at: None,
        completed_at: None,
        last_error: None,
    }
}
