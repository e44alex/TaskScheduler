use axum::{
    Json,
    extract::{
        Path,
        Query,
        State,
    },
    http::StatusCode,
};
use uuid::Uuid;

use super::{
    dto::{
        JobResponse,
        ListJobsQuery,
        SubmitJobRequest,
        SubmitJobResponse,
    },
    error::ApiError,
};
use crate::state::AppState;

pub async fn submit(
    State(state): State<AppState>,
    Json(req): Json<SubmitJobRequest>, // body extractor: must be last
) -> Result<(StatusCode, Json<SubmitJobResponse>), ApiError> {
    let job = state.jobs.submit(req.into()).await?;
    Ok((StatusCode::ACCEPTED, Json(SubmitJobResponse::from(&job))))
}

pub async fn list(
    State(state): State<AppState>,
    Query(query): Query<ListJobsQuery>,
) -> Result<Json<Vec<JobResponse>>, ApiError> {
    let jobs = state.jobs.list(query.limit, query.offset).await?;
    Ok(Json(jobs.iter().map(JobResponse::from).collect()))
}

pub async fn get(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<JobResponse>, ApiError> {
    let job = state.jobs.get(id).await?;
    Ok(Json(JobResponse::from(&job)))
}

pub async fn cancel(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<(StatusCode, Json<JobResponse>), ApiError> {
    let job = state.jobs.cancel(id).await?;
    Ok((StatusCode::ACCEPTED, Json(JobResponse::from(&job))))
}

pub async fn retry(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<(StatusCode, Json<JobResponse>), ApiError> {
    let job = state.jobs.retry(id).await?;
    Ok((StatusCode::ACCEPTED, Json(JobResponse::from(&job))))
}
