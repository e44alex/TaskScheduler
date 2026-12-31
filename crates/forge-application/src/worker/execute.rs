use forge_domain::{
    Job,
    JobStatus,
    RetryPolicy,
};

pub fn handle_job(mut job: Job, retry_policy: Option<RetryPolicy>) -> Job {
    if job.status != JobStatus::Pending {
        return job;
    }

    let max_retries = retry_policy.map_or(0, |policy| policy.max_retries);

    loop {
        job.status = JobStatus::Running;

        match run_handler(&job) {
            Ok(()) => {
                job.status = JobStatus::Completed;
                return job;
            }
            Err(error) => {
                job.last_error = Some(error);
                if job.attempts >= max_retries {
                    job.status = JobStatus::Failed;
                    return job;
                }
                job.attempts += 1;
            }
        }
    }
}

fn run_handler(job: &Job) -> Result<(), String> {
    if job.job_type == "toFail" {
        Err("Failed".to_string())
    } else {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use forge_domain::{
        Job,
        JobPriority,
        JobStatus,
        RetryPolicy,
    };
    use uuid::Uuid;

    use super::handle_job;

    const FAILING_JOB: &str = "toFail";
    const SUCCEEDING_JOB: &str = "toSucceed";

    #[test]
    fn failing_job_without_policy_is_failed() {
        let job = create_job(JobStatus::Pending, FAILING_JOB);

        let result = handle_job(job, None);

        assert_eq!(result.status, JobStatus::Failed);
        assert_eq!(result.attempts, 0);
        assert_eq!(result.last_error.as_deref(), Some("Failed"));
    }

    #[test]
    fn succeeding_job_is_completed() {
        let job = create_job(JobStatus::Pending, SUCCEEDING_JOB);

        let result = handle_job(job, None);

        assert_eq!(result.status, JobStatus::Completed);
        assert_eq!(result.last_error, None);
    }

    #[test]
    fn failing_job_is_retried_until_policy_limit_then_failed() {
        let job = create_job(JobStatus::Pending, FAILING_JOB);

        let result = handle_job(job, Some(retry_policy(3)));

        assert_eq!(result.status, JobStatus::Failed);
        assert_eq!(result.attempts, 3);
    }

    #[test]
    fn succeeding_job_with_policy_completes_without_retries() {
        let job = create_job(JobStatus::Pending, SUCCEEDING_JOB);

        let result = handle_job(job, Some(retry_policy(3)));

        assert_eq!(result.status, JobStatus::Completed);
        assert_eq!(result.attempts, 0);
    }

    #[test]
    fn failed_job_is_not_executed() {
        let job = create_job(JobStatus::Failed, SUCCEEDING_JOB);

        let result = handle_job(job.clone(), None);

        assert_eq!(result, job);
    }

    #[test]
    fn running_job_is_returned_unchanged() {
        let job = create_job(JobStatus::Running, SUCCEEDING_JOB);

        let result = handle_job(job.clone(), None);

        assert_eq!(result, job);
    }

    fn retry_policy(max_retries: u32) -> RetryPolicy {
        RetryPolicy {
            max_retries,
            initial_delay: 0,
            max_delay: 0,
            multiplier: 1.0,
            jitter: false,
        }
    }

    fn create_job(status: JobStatus, job_type: &str) -> Job {
        Job {
            id: Uuid::nil(),
            job_type: job_type.to_string(),
            payload: serde_json::Value::Object(serde_json::Map::new()),
            status,
            priority: JobPriority::Low,
            attempts: 0,
            max_retries: 0,
            created_at: Default::default(),
            scheduled_at: Default::default(),
            started_at: None,
            completed_at: None,
            last_error: None,
        }
    }
}
