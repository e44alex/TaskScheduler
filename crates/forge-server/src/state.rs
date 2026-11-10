use forge_application::job_manager::JobService;
use sqlx::PgPool;

/// Shared dependencies injected into HTTP handlers.
#[derive(Clone)]
pub struct AppState {
    pub db: PgPool,
    pub jobs: JobService,
}
