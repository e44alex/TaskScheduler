use axum::{
    Router,
    http::StatusCode,
    routing::{
        get,
        post,
    },
};

use super::{
    health,
    jobs,
};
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
    use std::{
        collections::BTreeSet,
        sync::Arc,
        time::Duration,
    };

    use axum::{
        Router,
        body::{
            Body,
            to_bytes,
        },
        http::{
            Method,
            Request,
            StatusCode,
            header,
        },
        response::Response,
    };
    use forge_application::{
        job_manager::JobService,
        test_util::{
            InMemoryJobRepository,
            job_with_status,
        },
    };
    use forge_domain::JobStatus;
    use serde_json::{
        Value,
        json,
    };
    use sqlx::postgres::PgPoolOptions;
    use tower::ServiceExt;
    use uuid::Uuid;

    use super::router;
    use crate::state::AppState;

    const UNREACHABLE_DB: &str = "postgres://forge@127.0.0.1:1/forge";

    fn app(repo: InMemoryJobRepository) -> Router {
        let db = PgPoolOptions::new()
            .acquire_timeout(Duration::from_millis(200))
            .connect_lazy(UNREACHABLE_DB)
            .expect("valid database url");

        router(AppState {
            db,
            jobs: JobService::new(Arc::new(repo)),
        })
    }

    fn empty_app() -> Router {
        app(InMemoryJobRepository::default())
    }

    fn app_with(status: JobStatus) -> (Router, Uuid) {
        let job = job_with_status(status);
        let id = job.id;
        (app(InMemoryJobRepository::with_jobs([job])), id)
    }

    async fn send(app: Router, request: Request<Body>) -> Response {
        app.oneshot(request).await.expect("router is infallible")
    }

    fn empty_request(method: Method, uri: &str) -> Request<Body> {
        Request::builder()
            .method(method)
            .uri(uri)
            .body(Body::empty())
            .expect("valid request")
    }

    fn json_request(uri: &str, body: &Value) -> Request<Body> {
        Request::builder()
            .method(Method::POST)
            .uri(uri)
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(body.to_string()))
            .expect("valid request")
    }

    async fn json_body(response: Response) -> Value {
        let bytes = to_bytes(response.into_body(), usize::MAX)
            .await
            .expect("readable body");
        serde_json::from_slice(&bytes).expect("json body")
    }

    async fn status_of(method: Method, uri: &str) -> StatusCode {
        send(empty_app(), empty_request(method, uri)).await.status()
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
    async fn submit_returns_accepted_with_pending_job() {
        let body = json!({
            "type": "document.generate",
            "payload": { "document_id": "123", "format": "pdf" },
            "priority": "high",
            "max_retries": 3,
        });

        let response = send(empty_app(), json_request("/api/v1/jobs", &body)).await;

        assert_eq!(response.status(), StatusCode::ACCEPTED);
        let json = json_body(response).await;
        assert_eq!(json["status"], "pending");
        let id = json["id"].as_str().expect("id is a string");
        assert!(Uuid::parse_str(id).is_ok(), "{id}");
    }

    #[tokio::test]
    async fn submit_without_json_content_type_is_unsupported_media_type() {
        let request = Request::builder()
            .method(Method::POST)
            .uri("/api/v1/jobs")
            .body(Body::from(r#"{"type":"x","payload":{}}"#))
            .expect("valid request");

        let response = send(empty_app(), request).await;

        assert_eq!(response.status(), StatusCode::UNSUPPORTED_MEDIA_TYPE);
    }

    #[tokio::test]
    async fn submit_with_missing_type_is_unprocessable() {
        let request = json_request("/api/v1/jobs", &json!({ "payload": {} }));

        let response = send(empty_app(), request).await;

        assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);
    }

    #[tokio::test]
    async fn list_returns_stored_jobs() {
        let repo = InMemoryJobRepository::with_jobs([
            job_with_status(JobStatus::Pending),
            job_with_status(JobStatus::Failed),
        ]);

        let response = send(
            app(repo),
            empty_request(Method::GET, "/api/v1/jobs?limit=10"),
        )
        .await;

        assert_eq!(response.status(), StatusCode::OK);
        let json = json_body(response).await;
        assert_eq!(json.as_array().map(Vec::len), Some(2));
    }

    #[tokio::test]
    async fn list_with_non_numeric_limit_is_bad_request() {
        assert_eq!(
            status_of(Method::GET, "/api/v1/jobs?limit=lots").await,
            StatusCode::BAD_REQUEST
        );
    }

    #[tokio::test]
    async fn get_returns_stored_job() {
        let (app, id) = app_with(JobStatus::Pending);

        let response = send(
            app,
            empty_request(Method::GET, &format!("/api/v1/jobs/{id}")),
        )
        .await;

        assert_eq!(response.status(), StatusCode::OK);
        let json = json_body(response).await;
        assert_eq!(json["id"], id.to_string());
        assert_eq!(json["type"], "test.job");
        assert_eq!(json["status"], "pending");

        // forge-dashboard reads these fields through its own copy of the type
        let fields: BTreeSet<&str> = json
            .as_object()
            .expect("json object")
            .keys()
            .map(String::as_str)
            .collect();
        assert_eq!(
            fields,
            BTreeSet::from([
                "attempts",
                "completed_at",
                "created_at",
                "id",
                "last_error",
                "max_retries",
                "scheduled_at",
                "started_at",
                "status",
                "type",
            ])
        );
    }

    #[tokio::test]
    async fn get_unknown_job_is_not_found_with_error_body() {
        let uri = format!("/api/v1/jobs/{}", Uuid::now_v7());

        let response = send(empty_app(), empty_request(Method::GET, &uri)).await;

        assert_eq!(response.status(), StatusCode::NOT_FOUND);
        let json = json_body(response).await;
        let error = json["error"].as_str().expect("error message");
        assert!(error.contains("not found"), "{error}");
    }

    #[tokio::test]
    async fn job_routes_reject_malformed_ids() {
        let endpoints = [
            (Method::GET, "/api/v1/jobs/42"),
            (Method::POST, "/api/v1/jobs/42/cancel"),
            (Method::POST, "/api/v1/jobs/42/retry"),
        ];

        for (method, uri) in endpoints {
            assert_eq!(
                status_of(method.clone(), uri).await,
                StatusCode::BAD_REQUEST,
                "{method} {uri}"
            );
        }
    }

    #[tokio::test]
    async fn cancel_pending_job_is_accepted() {
        let (app, id) = app_with(JobStatus::Pending);

        let response = send(
            app,
            empty_request(Method::POST, &format!("/api/v1/jobs/{id}/cancel")),
        )
        .await;

        assert_eq!(response.status(), StatusCode::ACCEPTED);
        assert_eq!(json_body(response).await["status"], "cancelled");
    }

    #[tokio::test]
    async fn cancel_completed_job_is_conflict() {
        let (app, id) = app_with(JobStatus::Completed);

        let response = send(
            app,
            empty_request(Method::POST, &format!("/api/v1/jobs/{id}/cancel")),
        )
        .await;

        assert_eq!(response.status(), StatusCode::CONFLICT);
    }

    #[tokio::test]
    async fn retry_failed_job_is_accepted() {
        let (app, id) = app_with(JobStatus::Failed);

        let response = send(
            app,
            empty_request(Method::POST, &format!("/api/v1/jobs/{id}/retry")),
        )
        .await;

        assert_eq!(response.status(), StatusCode::ACCEPTED);
        assert_eq!(json_body(response).await["status"], "retrying");
    }

    #[tokio::test]
    async fn retry_pending_job_is_conflict() {
        let (app, id) = app_with(JobStatus::Pending);

        let response = send(
            app,
            empty_request(Method::POST, &format!("/api/v1/jobs/{id}/retry")),
        )
        .await;

        assert_eq!(response.status(), StatusCode::CONFLICT);
    }
}
