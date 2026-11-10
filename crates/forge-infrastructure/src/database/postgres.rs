use sqlx::PgPool;

pub struct Postgres {
    database: String,
    pool: PgPool,
}
