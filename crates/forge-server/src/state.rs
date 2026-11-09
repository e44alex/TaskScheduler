use sqlx::PgPool;

/// Shared dependencies injected into HTTP handlers.
#[derive(Clone)]
pub struct AppState {
    pub db: PgPool,
}
