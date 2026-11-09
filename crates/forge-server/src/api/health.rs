use std::time::Duration;

use axum::{
    extract::State,
    http::StatusCode,
};
use tracing::warn;

use crate::state::AppState;

const READINESS_TIMEOUT: Duration = Duration::from_secs(2);

pub async fn live() -> StatusCode {
    StatusCode::OK
}

pub async fn ready(State(state): State<AppState>) -> StatusCode {
    let ping = sqlx::query("SELECT 1").execute(&state.db);

    match tokio::time::timeout(READINESS_TIMEOUT, ping).await {
        Ok(Ok(_)) => StatusCode::OK,
        Ok(Err(error)) => {
            warn!(%error, "readiness check failed");
            StatusCode::SERVICE_UNAVAILABLE
        }
        Err(_) => {
            warn!("readiness check timed out");
            StatusCode::SERVICE_UNAVAILABLE
        }
    }
}
