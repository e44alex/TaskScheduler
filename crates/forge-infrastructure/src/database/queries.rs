//! SQL for the `jobs` table. Column order must match `JobRow` and the bind order in
//! `repository.rs`.

macro_rules! job_columns {
    () => {
        "id, job_type, payload, status, priority, attempts, max_retries, \
         created_at, scheduled_at, started_at, completed_at, last_error"
    };
}

pub const INSERT_JOB: &str = concat!(
    "INSERT INTO jobs (",
    job_columns!(),
    ") VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12)"
);

pub const SELECT_JOB_BY_ID: &str = concat!("SELECT ", job_columns!(), " FROM jobs WHERE id = $1");

pub const LIST_JOBS: &str = concat!(
    "SELECT ",
    job_columns!(),
    " FROM jobs ORDER BY created_at DESC, id DESC LIMIT $1 OFFSET $2"
);

pub const UPDATE_JOB: &str = "UPDATE jobs \
     SET status = $2, attempts = $3, scheduled_at = $4, started_at = $5, completed_at = $6, last_error = $7 \
     WHERE id = $1";
