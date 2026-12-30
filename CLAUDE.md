# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

Forge: an asynchronous job processing engine in Rust, built as a modular monolith (one process, one binary: `forge-server`).

## Commands

```sh
./setup.sh                                             # .env, Postgres container, database, migrations
cargo run -p forge-server                              # http://localhost:8080/health/live
cargo +nightly fmt --all                               # nightly required: rustfmt.toml uses unstable options
cargo clippy --workspace --all-targets -- -D warnings  # warnings fail CI
sqlx migrate add <name>                                # new migration in migrations/ (run from repo root)
sqlx migrate run
```

Dashboard, run in `crates/forge-dashboard` (needs Trunk):

```sh
trunk serve            # http://localhost:8081/dashboard, passes /api to forge-server on 8080
trunk build --release  # writes dist/, which forge-server embeds; build it before a release build of the server
```

Tests:

```sh
cargo test --workspace                                       # everything; needs Postgres
cargo test --workspace --lib --bins                          # unit and router tests only; no database
cargo test -p forge-infrastructure --test pg_job_repository  # Postgres tests only
cargo test -p forge-application <test_name>                  # single test by name substring
```

The Postgres tests use `#[sqlx::test]`, which creates a temporary database per test on the server in `DATABASE_URL`. Start it with `docker compose up -d --wait`. They are not `#[ignore]`d: without a server they fail with `PoolTimedOut` after about 30 seconds, and `-- --ignored` runs none of them.

## Architecture

Dependencies point inward: `forge-server` → `forge-infrastructure` → `forge-application` → `forge-domain`.

- `forge-domain`: `Job` and its rules. Must not depend on Tokio, Axum, SQLx or HTTP types. Status changes are methods on `Job` in `job/transition.rs` that consume the job and return `Result<Job, TransitionError>`. Add new transitions there, not in the service or handlers.
- `forge-application`: `JobService` (use cases) and the `JobRepository` port it calls through `Arc<dyn JobRepository>`.
- `forge-infrastructure`: `PgJobRepository`, the SQLx adapter for that port.
- `forge-server`: composition root. `main.rs` builds the pool, repository and service into `AppState`; `api/` holds routes, handlers and DTOs, `dashboard.rs` serves the built dashboard under `/dashboard`.
- `forge-dashboard`: Leptos app that runs in the browser. It depends on no other Forge crate and calls only `/api/v1`. It has its own copy of the job response in `api.rs`; `get_returns_stored_job` in `api/routes.rs` pins the field names, so change both together.

Errors pass through one path: `TransitionError` and `RepositoryError` → `JobServiceError` → `ApiError` (`api/error.rs`), which maps to 404, 409 or 500. `RepositoryError` hides its source in the response; the detail is only logged.

### Persistence

- SQL is runtime-checked (`sqlx::query`, not the `query!` macros), so the build needs no database, and only the Postgres tests catch SQL mistakes.
- Adding a `Job` column means keeping these in step: a migration, `job_columns!`, the `INSERT_JOB` placeholders and `UPDATE_JOB` in `queries.rs`, `JobRow`/`JobParams` in `row_mapping.rs`, and the bind order in `repository.rs`.
- Status names come from `JobStatus::as_str`, which must match the `ck_jobs_status` constraint and is also the API output. Priority is stored as 0–3, where higher runs first.
- `Job.payload` is a JSON `String` in the domain and `JSONB` in the database, so key order and whitespace are not preserved on a round trip.
- `JobRepository::update` overwrites by id with no check on the current status. `cancel` and `retry` read, transition, then update without a transaction.

### Test doubles

`forge-application`'s `test-util` feature exposes `InMemoryJobRepository` and `job_with_status` to other crates' tests. Router tests in `api/routes.rs` use them with a lazy pool to an unreachable database. The in-memory repository is more lenient than Postgres: a duplicate insert or an update of a missing job succeeds there and is an error in `PgJobRepository`.

## Spec versus code

`CONTEXT.md` is the glossary; use its terms in code and docs.

`docs/SPEC.md` is the v1 target, not a description of the current state. Check the code before relying on it. Build order is in `tasks/plan.md`, progress in `tasks/todo.md`.

- Not built yet: worker pool, job claiming, leases and recovery, handler registry, `job_attempts` records, idempotency keys, list filters, metrics, graceful shutdown. Submitted jobs stay `pending`.
- The schema is ahead of the code: `worker_id`, `lease_expires_at`, `idempotency_key`, `result` and the `job_attempts` table exist but nothing reads or writes them.
- `worker::handle_job` is a synchronous placeholder that nothing calls outside its tests. It increments `attempts` only when it retries; the spec counts every started attempt. It also reads `RetryPolicy.max_retries` and ignores `Job.max_retries`, which the spec makes authoritative.
- A submit request without `max_retries` gets 0 (`api/dto.rs`); the spec wants the job type's default, then 3.
- Cancelling a running job returns 409; the spec stores a request (`cancel_requested_at`, not in the schema yet) and waits for the handler to stop.
- `cancel` does not set `completed_at`; the spec sets it for every terminal state.
- API writes are not guarded against a concurrent status change; the spec requires it.
- The `job_attempts` outcome constraint lacks `lost` and `interrupted`.

Design constraints from the spec that shape new work: PostgreSQL is the only source of truth for the queue (no Redis or in-memory queue), workers run inside the `forge-server` process, execution is at-least-once, and job payloads are never logged in full.

## Configuration

`config.rs` reads environment variables (`.env` is loaded if present) and invalid values abort startup. `.env.example` lists them. `Config` has no `Debug` impl on purpose, because `database_url` holds credentials.
