pub mod routes;

use crate::routes::root;
use axum::Router;
use axum::routing::get;
use dotenvy::dotenv;
use sqlx::postgres::PgPoolOptions;
use tracing::info;

#[tokio::main]
async fn main() -> Result<(), sqlx::Error> {
    dotenv().ok();
    let url = std::env::var("DATABASE_URL").expect("DATABASE_URL must be set");

    let _pool = PgPoolOptions::new().connect(&url).await?;
    println!("Connected to the database!");

    let app = Router::new()
        .route("/", get(root))
        .route("/health", get(routes::health))
        .route("/not_found", get(routes::not_found))
        .route(
            "/jobs",
            get(routes::jobs)
                .post(routes::create_job)
                .put(routes::update_job)
                .delete(routes::delete_job),
        );

    let listener = tokio::net::TcpListener::bind("0.0.0.0:5000").await?;
    info!("Server is running on http://0.0.0.0:5000");
    axum::serve(listener, app).await?;

    Ok(())
}
