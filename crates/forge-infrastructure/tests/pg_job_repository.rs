//! Real-Postgres tests; ignored in CI. Run: `docker compose up -d --wait && cargo test -p
//! forge-infrastructure -- --ignored`

use chrono::{
    DateTime,
    Duration,
    Utc,
};
use forge_application::{
    job_manager::repository::{
        JobRepository,
        Page,
    },
    test_util::job_with_status,
};
use forge_domain::{
    Job,
    JobPriority,
    JobStatus,
};
use forge_infrastructure::database::PgJobRepository;
use sqlx::PgPool;
use uuid::Uuid;

/// Postgres TIMESTAMPTZ has microsecond precision, so fixtures use whole seconds.
fn at(seconds: i64) -> DateTime<Utc> {
    DateTime::<Utc>::UNIX_EPOCH + Duration::seconds(seconds)
}

fn created_at(seconds: i64) -> Job {
    Job {
        created_at: at(seconds),
        scheduled_at: at(seconds),
        ..job_with_status(JobStatus::Pending)
    }
}

/// Every optional field populated, so a round trip exercises each column mapping.
fn fully_populated_job() -> Job {
    Job {
        job_type: "document.generate".to_string(),
        payload: r#"{"document_id":"123","format":"pdf"}"#.to_string(), /* compact + sorted keys: JSONB round-trip form */
        priority: JobPriority::Critical,
        attempts: 2,
        max_retries: 5,
        created_at: at(10),
        scheduled_at: at(20),
        started_at: Some(at(30)),
        completed_at: Some(at(40)),
        last_error: Some("handler timed out".to_string()),
        ..job_with_status(JobStatus::Failed)
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn insert_then_find_by_id_round_trips_every_field(pool: PgPool) {
    let repo = PgJobRepository::new(pool);
    let job = fully_populated_job();

    repo.insert(&job).await.expect("inserted");
    let found = repo.find_by_id(job.id).await.expect("queried");

    assert_eq!(found, Some(job));
}

#[sqlx::test(migrations = "../../migrations")]
async fn find_by_id_returns_none_for_unknown_id(pool: PgPool) {
    let repo = PgJobRepository::new(pool);

    let found = repo.find_by_id(Uuid::now_v7()).await.expect("queried");

    assert_eq!(found, None);
}

#[sqlx::test(migrations = "../../migrations")]
async fn insert_rejects_duplicate_id(pool: PgPool) {
    let repo = PgJobRepository::new(pool);
    let job = created_at(0);
    repo.insert(&job).await.expect("first insert");

    let result = repo.insert(&job).await;

    assert!(result.is_err());
}

#[sqlx::test(migrations = "../../migrations")]
async fn list_returns_newest_first_and_pages_with_limit_and_offset(pool: PgPool) {
    let repo = PgJobRepository::new(pool);
    let (oldest, middle, newest) = (created_at(1), created_at(2), created_at(3));
    for job in [&middle, &oldest, &newest] {
        repo.insert(job).await.expect("inserted");
    }

    let first_page = repo
        .list(Page {
            limit: 2,
            offset: 0,
        })
        .await
        .expect("listed");
    let second_page = repo
        .list(Page {
            limit: 2,
            offset: 2,
        })
        .await
        .expect("listed");

    assert_eq!(first_page, vec![newest, middle]);
    assert_eq!(second_page, vec![oldest]);
}

#[sqlx::test(migrations = "../../migrations")]
async fn update_persists_lifecycle_fields(pool: PgPool) {
    let repo = PgJobRepository::new(pool);
    let job = created_at(0);
    repo.insert(&job).await.expect("inserted");
    let changed = Job {
        status: JobStatus::Failed,
        attempts: 3,
        scheduled_at: at(100),
        started_at: Some(at(110)),
        completed_at: Some(at(120)),
        last_error: Some("boom".to_string()),
        ..job.clone()
    };

    repo.update(&changed).await.expect("updated");
    let found = repo.find_by_id(job.id).await.expect("queried");

    assert_eq!(found, Some(changed));
}

#[sqlx::test(migrations = "../../migrations")]
async fn update_of_missing_job_is_an_error(pool: PgPool) {
    let repo = PgJobRepository::new(pool);

    let result = repo.update(&created_at(0)).await;

    assert!(result.is_err());
}
