use chrono::{
    DateTime,
    Utc,
};

use crate::{
    Job,
    JobStatus,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TransitionError {
    pub from: JobStatus,
    pub to: JobStatus,
}

impl std::fmt::Display for TransitionError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "cannot transition job from {:?} to {:?}",
            self.from, self.to
        )
    }
}

impl std::error::Error for TransitionError {}

impl Job {
    pub fn cancel(self) -> Result<Self, TransitionError> {
        match self.status {
            JobStatus::Pending | JobStatus::Retrying => Ok(Self {
                status: JobStatus::Cancelled,
                ..self
            }),
            from => Err(TransitionError {
                from,
                to: JobStatus::Cancelled,
            }),
        }
    }

    /// Manual retry of a failed job: re-queued at `now`, attempts counter preserved.
    pub fn retry(self, now: DateTime<Utc>) -> Result<Self, TransitionError> {
        match self.status {
            JobStatus::Failed => Ok(Self {
                status: JobStatus::Retrying,
                scheduled_at: now,
                completed_at: None,
                ..self
            }),
            from => Err(TransitionError {
                from,
                to: JobStatus::Retrying,
            }),
        }
    }
}

#[cfg(test)]
mod tests {
    use chrono::{
        DateTime,
        Duration,
        Utc,
    };
    use uuid::Uuid;

    use super::TransitionError;
    use crate::{
        Job,
        JobPriority,
        JobStatus,
    };

    const ALL_STATUSES: [JobStatus; 6] = [
        JobStatus::Pending,
        JobStatus::Running,
        JobStatus::Retrying,
        JobStatus::Completed,
        JobStatus::Failed,
        JobStatus::Cancelled,
    ];

    fn job(status: JobStatus) -> Job {
        let created_at = DateTime::<Utc>::UNIX_EPOCH;
        Job {
            id: Uuid::nil(),
            job_type: "test".to_string(),
            payload: "{}".to_string().parse().unwrap(),
            status,
            priority: JobPriority::Normal,
            attempts: 2,
            max_retries: 3,
            created_at,
            scheduled_at: created_at,
            started_at: None,
            completed_at: Some(created_at),
            last_error: Some("boom".to_string()),
        }
    }

    #[test]
    fn cancel_moves_pending_and_retrying_jobs_to_cancelled() {
        for status in [JobStatus::Pending, JobStatus::Retrying] {
            let cancelled = job(status).cancel().expect("cancellable");

            assert_eq!(cancelled.status, JobStatus::Cancelled, "{status:?}");
        }
    }

    #[test]
    fn cancel_rejects_running_and_terminal_jobs() {
        let rejected = [
            JobStatus::Running,
            JobStatus::Completed,
            JobStatus::Failed,
            JobStatus::Cancelled,
        ];

        for status in rejected {
            assert_eq!(
                job(status).cancel(),
                Err(TransitionError {
                    from: status,
                    to: JobStatus::Cancelled,
                }),
                "{status:?}"
            );
        }
    }

    #[test]
    fn retry_requeues_failed_job_and_keeps_attempts() {
        let now = DateTime::<Utc>::UNIX_EPOCH + Duration::hours(1);

        let retried = job(JobStatus::Failed).retry(now).expect("retryable");

        assert_eq!(retried.status, JobStatus::Retrying);
        assert_eq!(retried.scheduled_at, now);
        assert_eq!(retried.completed_at, None);
        assert_eq!(retried.attempts, 2);
        assert_eq!(retried.last_error.as_deref(), Some("boom"));
    }

    #[test]
    fn retry_rejects_every_status_except_failed() {
        let now = Utc::now();

        for status in ALL_STATUSES.into_iter().filter(|s| *s != JobStatus::Failed) {
            assert_eq!(
                job(status).retry(now),
                Err(TransitionError {
                    from: status,
                    to: JobStatus::Retrying,
                }),
                "{status:?}"
            );
        }
    }
}
