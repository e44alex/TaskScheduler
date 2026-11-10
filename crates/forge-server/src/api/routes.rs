use axum::{
    Router,
    http::StatusCode,
    routing::{get, post},
};

use super::{health, jobs};
use crate::state::AppState;

pub fn router(state: AppState) -> Router {
    Router::new()
        .route("/health/live", get(health::live))
        .route("/health/ready", get(health::ready))
        .nest("/api/v1", api_v1())
        .fallback(not_found)
        .with_state(state)
}

fn api_v1() -> Router<AppState> {
    Router::new()
        .route("/jobs", get(jobs::list).post(jobs::submit))
        .route("/jobs/{id}", get(jobs::get))
        .route("/jobs/{id}/cancel", post(jobs::cancel))
        .route("/jobs/{id}/retry", post(jobs::retry))
}

async fn not_found() -> StatusCode {
    StatusCode::NOT_FOUND
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;
    use std::time::Duration;

    use super::router;
    use crate::state::AppState;
    use axum::{
        body::Body,
        http::{Method, Request, StatusCode},
    };
    use forge_application::job_manager::JobService;
    use forge_infrastructure::database::row_mapping::PgJobRepository;
    use sqlx::postgres::PgPoolOptions;
    use tower::ServiceExt;

    const UNREACHABLE_DB: &str = "postgres://forge@127.0.0.1:1/forge";

    async fn status_of(method: Method, uri: &str) -> StatusCode {
        let db = PgPoolOptions::new()
            .acquire_timeout(Duration::from_millis(200))
            .connect_lazy(UNREACHABLE_DB)
            .expect("valid database url");
        let request = Request::builder()
            .method(method)
            .uri(uri)
            .body(Body::empty())
            .expect("valid request");

        let repo = Arc::new(PgJobRepository::new(db.clone()));
        let jobs = JobService::new(repo);

        router(AppState { db, jobs })
            .oneshot(request)
            .await
            .expect("router is infallible")
            .status()
    }

    #[tokio::test]
    async fn liveness_returns_ok() {
        assert_eq!(status_of(Method::GET, "/health/live").await, StatusCode::OK);
    }

    #[tokio::test]
    async fn readiness_returns_unavailable_when_database_is_unreachable() {
        assert_eq!(
            status_of(Method::GET, "/health/ready").await,
            StatusCode::SERVICE_UNAVAILABLE
        );
    }

    #[tokio::test]
    async fn unknown_routes_return_not_found() {
        for uri in ["/", "/nope", "/api/v1/nope"] {
            assert_eq!(
                status_of(Method::GET, uri).await,
                StatusCode::NOT_FOUND,
                "{uri}"
            );
        }
    }

    #[tokio::test]
    async fn job_endpoints_are_not_implemented_yet() {
        let endpoints = [
            (Method::POST, "/api/v1/jobs"),
            (Method::GET, "/api/v1/jobs"),
            (Method::GET, "/api/v1/jobs/42"),
            (Method::POST, "/api/v1/jobs/42/cancel"),
            (Method::POST, "/api/v1/jobs/42/retry"),
        ];

        for (method, uri) in endpoints {
            assert_eq!(
                status_of(method.clone(), uri).await,
                StatusCode::NOT_IMPLEMENTED,
                "{method} {uri}"
            );
        }
    }
}
