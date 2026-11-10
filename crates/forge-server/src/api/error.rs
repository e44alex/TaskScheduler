use axum::{
    Json,
    http::StatusCode,
    response::{
        IntoResponse,
        Response,
    },
};
use forge_application::job_manager::JobServiceError;
use serde_json::json;
use tracing::error;

/// Newtype so we can implement axum's `IntoResponse` for the application's error (orphan rule).
pub struct ApiError(JobServiceError);

impl From<JobServiceError> for ApiError {
    fn from(error: JobServiceError) -> Self {
        Self(error)
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let status = match &self.0 {
            JobServiceError::NotFound(_) => StatusCode::NOT_FOUND,
            JobServiceError::InvalidTransition(_) => StatusCode::CONFLICT,
            JobServiceError::Repository(_) => {
                error!(error = ?self.0, "job repository failure");
                StatusCode::INTERNAL_SERVER_ERROR
            }
        };

        (status, Json(json!({ "error": self.0.to_string() }))).into_response()
    }
}
