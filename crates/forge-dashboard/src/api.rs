use chrono::{
    DateTime,
    Utc,
};
use gloo_net::http::{
    Request,
    RequestBuilder,
    Response,
};
use leptos::{
    logging,
    web_sys::AbortSignal,
};
use serde::{
    Deserialize,
    de::DeserializeOwned,
};

const JOBS_URL: &str = "/api/v1/jobs";
const REQUEST_TIMEOUT_MS: u32 = 10_000;

#[derive(Debug, Clone, PartialEq, Eq, Hash, Deserialize)]
pub struct Job {
    pub id: String,
    #[serde(rename = "type")]
    pub job_type: String,
    pub status: JobStatus,
    pub attempts: u32,
    pub max_retries: u32,
    pub created_at: DateTime<Utc>,
    pub scheduled_at: DateTime<Utc>,
    pub started_at: Option<DateTime<Utc>>,
    pub completed_at: Option<DateTime<Utc>>,
    pub last_error: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum JobStatus {
    Pending,
    Running,
    Retrying,
    Completed,
    Failed,
    Cancelled,
}

impl JobStatus {
    pub fn label(self) -> &'static str {
        match self {
            Self::Pending => "Pending",
            Self::Running => "Running",
            Self::Retrying => "Retrying",
            Self::Completed => "Completed",
            Self::Failed => "Failed",
            Self::Cancelled => "Cancelled",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ApiError {
    NotFound,
    Conflict,
    Server,
    Unreachable,
}

impl ApiError {
    fn from_status(status: u16) -> Self {
        match status {
            // 400 and 405 come from job links whose id is not a UUID
            400 | 404 | 405 => Self::NotFound,
            409 => Self::Conflict,
            _ => Self::Server,
        }
    }
}

pub async fn list_jobs(limit: u32, offset: u32) -> Result<Vec<Job>, ApiError> {
    read(Request::get(&format!(
        "{JOBS_URL}?limit={limit}&offset={offset}"
    )))
    .await
}

pub async fn get_job(id: String) -> Result<Job, ApiError> {
    read(Request::get(&format!("{JOBS_URL}/{id}"))).await
}

pub async fn cancel_job(id: &str) -> Result<(), ApiError> {
    send(Request::post(&format!("{JOBS_URL}/{id}/cancel")))
        .await
        .map(drop)
}

pub async fn retry_job(id: &str) -> Result<(), ApiError> {
    send(Request::post(&format!("{JOBS_URL}/{id}/retry")))
        .await
        .map(drop)
}

async fn read<T: DeserializeOwned>(request: RequestBuilder) -> Result<T, ApiError> {
    send(request).await?.json().await.map_err(|error| {
        logging::error!("unreadable response: {error}");
        ApiError::Server
    })
}

async fn send(request: RequestBuilder) -> Result<Response, ApiError> {
    // without a limit, one request that never ends would block every later reload
    let timeout = AbortSignal::timeout_with_u32(REQUEST_TIMEOUT_MS);
    let response = request
        .abort_signal(Some(&timeout))
        .send()
        .await
        .map_err(|error| {
            logging::error!("request failed: {error}");
            ApiError::Unreachable
        })?;
    if !response.ok() {
        return Err(ApiError::from_status(response.status()));
    }

    Ok(response)
}

#[cfg(test)]
mod tests {
    use super::{
        ApiError,
        Job,
        JobStatus,
    };

    fn read_job(status: &str) -> Job {
        let json = format!(
            r#"{{
                "id": "0192f0c4-7d1e-7a52-b1c3-5e0d9c41a3f1",
                "type": "document.generate",
                "status": "{status}",
                "priority": "high",
                "attempts": 0,
                "max_retries": 3,
                "created_at": "2026-12-30T12:01:02Z",
                "scheduled_at": "2026-12-30T12:01:40.5Z",
                "started_at": null,
                "completed_at": null,
                "last_error": null
            }}"#
        );
        serde_json::from_str(&json).expect("readable job")
    }

    #[test]
    fn reads_job_with_empty_dates_and_ignores_unknown_fields() {
        let job = read_job("pending");

        assert_eq!(job.id, "0192f0c4-7d1e-7a52-b1c3-5e0d9c41a3f1");
        assert_eq!(job.job_type, "document.generate");
        assert_eq!(job.max_retries, 3);
        assert_eq!(job.created_at.to_rfc3339(), "2026-12-30T12:01:02+00:00");
        assert_eq!(job.started_at, None);
        assert_eq!(job.completed_at, None);
        assert_eq!(job.last_error, None);
    }

    #[test]
    fn reads_every_status() {
        let expected = [
            ("pending", JobStatus::Pending, "Pending"),
            ("running", JobStatus::Running, "Running"),
            ("retrying", JobStatus::Retrying, "Retrying"),
            ("completed", JobStatus::Completed, "Completed"),
            ("failed", JobStatus::Failed, "Failed"),
            ("cancelled", JobStatus::Cancelled, "Cancelled"),
        ];

        for (name, status, label) in expected {
            assert_eq!(read_job(name).status, status);
            assert_eq!(status.label(), label);
        }
    }

    #[test]
    fn maps_http_status_to_error() {
        let expected = [
            (400, ApiError::NotFound),
            (404, ApiError::NotFound),
            (405, ApiError::NotFound),
            (409, ApiError::Conflict),
            (500, ApiError::Server),
            (503, ApiError::Server),
        ];

        for (status, error) in expected {
            assert_eq!(ApiError::from_status(status), error, "{status}");
        }
    }
}
