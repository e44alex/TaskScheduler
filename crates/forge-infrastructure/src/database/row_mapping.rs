//! Translation between domain `Job` and the `jobs` table's column types.

use chrono::{
    DateTime,
    Utc,
};
use forge_domain::{
    Job,
    JobPriority,
};
use uuid::Uuid;

#[derive(Debug, thiserror::Error)]
pub enum MappingError {
    #[error("unknown job status {0:?}")]
    UnknownStatus(String),
    #[error("unknown job priority {0}")]
    UnknownPriority(i16),
    #[error("{column} value {value} is out of range")]
    OutOfRange { column: &'static str, value: i64 },
    #[error("job payload is not valid JSON")]
    InvalidPayload(#[source] serde_json::Error),
}

/// One `jobs` row as read from the database.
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
    type Error = MappingError;

    fn try_from(row: JobRow) -> Result<Self, Self::Error> {
        Ok(Self {
            id: row.id,
            job_type: row.job_type,
            payload: row.payload.to_string(),
            status: row
                .status
                .parse()
                .map_err(|_| MappingError::UnknownStatus(row.status))?,
            priority: priority_from_db(row.priority)?,
            attempts: counter_from_db("attempts", row.attempts)?,
            max_retries: counter_from_db("max_retries", row.max_retries)?,
            created_at: row.created_at,
            scheduled_at: row.scheduled_at,
            started_at: row.started_at,
            completed_at: row.completed_at,
            last_error: row.last_error,
        })
    }
}

/// `Job` fields that need conversion before binding; the rest bind as-is.
pub(crate) struct JobParams {
    pub payload: serde_json::Value,
    pub status: &'static str,
    pub priority: i16,
    pub attempts: i32,
    pub max_retries: i32,
}

impl TryFrom<&Job> for JobParams {
    type Error = MappingError;

    fn try_from(job: &Job) -> Result<Self, Self::Error> {
        Ok(Self {
            payload: serde_json::from_str(&job.payload).map_err(MappingError::InvalidPayload)?,
            status: job.status.as_str(),
            priority: priority_to_db(job.priority),
            attempts: counter_to_db("attempts", job.attempts)?,
            max_retries: counter_to_db("max_retries", job.max_retries)?,
        })
    }
}

/// Higher value = higher priority; `ix_jobs_pending` orders by `priority DESC`.
fn priority_to_db(priority: JobPriority) -> i16 {
    match priority {
        JobPriority::Low => 0,
        JobPriority::Normal => 1,
        JobPriority::High => 2,
        JobPriority::Critical => 3,
    }
}

fn priority_from_db(value: i16) -> Result<JobPriority, MappingError> {
    match value {
        0 => Ok(JobPriority::Low),
        1 => Ok(JobPriority::Normal),
        2 => Ok(JobPriority::High),
        3 => Ok(JobPriority::Critical),
        other => Err(MappingError::UnknownPriority(other)),
    }
}

fn counter_from_db(column: &'static str, value: i32) -> Result<u32, MappingError> {
    u32::try_from(value).map_err(|_| MappingError::OutOfRange {
        column,
        value: i64::from(value),
    })
}

fn counter_to_db(column: &'static str, value: u32) -> Result<i32, MappingError> {
    i32::try_from(value).map_err(|_| MappingError::OutOfRange {
        column,
        value: i64::from(value),
    })
}

#[cfg(test)]
mod tests {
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

    use super::{
        JobParams,
        JobRow,
        MappingError,
        priority_from_db,
        priority_to_db,
    };

    const ALL_PRIORITIES: [JobPriority; 4] = [
        JobPriority::Low,
        JobPriority::Normal,
        JobPriority::High,
        JobPriority::Critical,
    ];

    fn row() -> JobRow {
        JobRow {
            id: Uuid::nil(),
            job_type: "test.job".to_string(),
            payload: serde_json::json!({ "k": 1 }),
            status: "retrying".to_string(),
            priority: 2,
            attempts: 1,
            max_retries: 3,
            created_at: DateTime::<Utc>::UNIX_EPOCH,
            scheduled_at: DateTime::<Utc>::UNIX_EPOCH,
            started_at: None,
            completed_at: None,
            last_error: Some("boom".to_string()),
        }
    }

    fn job() -> Job {
        Job::try_from(row()).expect("valid row")
    }

    #[test]
    fn maps_row_columns_to_domain_types() {
        let job = job();

        assert_eq!(job.status, JobStatus::Retrying);
        assert_eq!(job.priority, JobPriority::High);
        assert_eq!(job.attempts, 1);
        assert_eq!(job.max_retries, 3);
        assert_eq!(job.payload, r#"{"k":1}"#);
        assert_eq!(job.last_error.as_deref(), Some("boom"));
    }

    #[test]
    fn priority_round_trips_and_ranks_ascending() {
        let encoded: Vec<i16> = ALL_PRIORITIES.into_iter().map(priority_to_db).collect();

        assert_eq!(encoded, vec![0, 1, 2, 3]);
        for priority in ALL_PRIORITIES {
            assert_eq!(
                priority_from_db(priority_to_db(priority)).ok(),
                Some(priority)
            );
        }
    }

    #[test]
    fn rejects_unknown_status() {
        let row = JobRow {
            status: "paused".to_string(),
            ..row()
        };

        let result = Job::try_from(row);

        assert!(matches!(result, Err(MappingError::UnknownStatus(status)) if status == "paused"));
    }

    #[test]
    fn rejects_unknown_priority() {
        let result = Job::try_from(JobRow {
            priority: 7,
            ..row()
        });

        assert!(matches!(result, Err(MappingError::UnknownPriority(7))));
    }

    #[test]
    fn rejects_negative_attempts() {
        let result = Job::try_from(JobRow {
            attempts: -1,
            ..row()
        });

        assert!(matches!(
            result,
            Err(MappingError::OutOfRange {
                column: "attempts",
                value: -1
            })
        ));
    }

    #[test]
    fn encodes_job_for_binding() {
        let params = JobParams::try_from(&job()).expect("encodable");

        assert_eq!(params.status, "retrying");
        assert_eq!(params.priority, 2);
        assert_eq!(params.attempts, 1);
        assert_eq!(params.max_retries, 3);
        assert_eq!(params.payload, serde_json::json!({ "k": 1 }));
    }

    #[test]
    fn rejects_payload_that_is_not_json() {
        let job = Job {
            payload: "not json".to_string(),
            ..job()
        };

        assert!(matches!(
            JobParams::try_from(&job),
            Err(MappingError::InvalidPayload(_))
        ));
    }

    #[test]
    fn rejects_counter_too_large_for_integer_column() {
        let job = Job {
            max_retries: u32::MAX,
            ..job()
        };

        assert!(matches!(
            JobParams::try_from(&job),
            Err(MappingError::OutOfRange {
                column: "max_retries",
                ..
            })
        ));
    }
}
