mod api;
mod config;
mod dashboard;
mod observability;
mod state;

use crate::{
    config::Config,
    state::AppState,
};
use anyhow::{
    Context,
    Result,
};
use forge_application::job_manager::JobService;
use forge_infrastructure::database::PgJobRepository;
use sqlx::postgres::PgPoolOptions;
use std::sync::Arc;
use tokio::net::TcpListener;
use tracing::{
    info,
    warn,
};

#[tokio::main]
async fn main() -> Result<()> {
    load_dotenv()?;
    let config = Config::from_env()?;
    observability::init_tracing(&config.log_level)?;

    let db = PgPoolOptions::new()
        .connect(&config.database_url)
        .await
        .context("failed to connect to database")?;
    info!("connected to database");

    let repo = Arc::new(PgJobRepository::new(db.clone()));
    let app = api::router(AppState {
        db,
        jobs: JobService::new(repo),
    })
    .merge(dashboard::router());
    if !dashboard::is_built() {
        warn!("dashboard is not built, /dashboard returns 404");
    }

    let listener = TcpListener::bind(config.http_addr)
        .await
        .with_context(|| format!("failed to bind {}", config.http_addr))?;
    info!(addr = %config.http_addr, "listening");

    axum::serve(listener, app)
        .await
        .context("server terminated")
}

fn load_dotenv() -> Result<()> {
    match dotenvy::dotenv() {
        Ok(_) => Ok(()),
        Err(error) if error.not_found() => Ok(()),
        Err(error) => Err(error).context("failed to load .env"),
    }
}
