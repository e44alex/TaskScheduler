# Forge
## High-Performance Job Processing Engine

**Document:** Technical Specification  
**Version:** 1.0  
**Status:** Draft / Ready for Implementation  
**Architecture:** Modular Monolith  
**Language:** Rust  
**License:** MIT (предлагается)

---

# 1. Project Overview

## 1.1. Purpose

Forge is a high-performance, asynchronous job processing engine written entirely in Rust.

The system provides an API for submitting background jobs, executing them concurrently using a configurable worker pool, tracking their lifecycle, handling failures and retries, and collecting operational metrics.

Forge is designed as a modular monolith with a clear separation between domain logic, application services, infrastructure, and runtime components.

The primary objectives are:

- Learn Rust through a realistic production-oriented application.
- Explore ownership, borrowing, traits, generics, and error handling.
- Understand async Rust and Tokio runtime.
- Implement safe concurrent job execution.
- Explore database transactions and job persistence.
- Build reliable retry, timeout, and cancellation mechanisms.
- Measure and optimize application performance.
- Implement production-oriented observability.

## 1.2. Non-goals

The following features are explicitly outside the scope of v1:

- Distributed coordination and cluster management.
- Multi-tenancy.
- Full web dashboard: graphs, counters, a workers page, filters and bulk actions. A small one that lists, shows, cancels and retries jobs is part of v1.
- Dynamic plugin loading.
- Message broker integration (Kafka, RabbitMQ, NATS).
- Distributed scheduling.
- Workflow orchestration and DAG execution.
- Exactly-once execution guarantees.
- Dynamic worker autoscaling.
- Arbitrary user-defined code execution.
- Authentication and authorization. The API trusts every caller that can reach it, so v1 must run on a trusted network.

These features may be considered for future versions.

## 1.3. Design Principles

1. **Correctness over performance.** Optimize only after establishing correctness and measurable baselines.
2. **Explicit ownership.** Prefer clear ownership and borrowing over unnecessary shared mutable state.
3. **Bounded concurrency.** Every execution path must have explicit resource limits.
4. **Durability.** Accepted jobs must survive application restarts.
5. **At-least-once execution.** Jobs may be executed more than once after failures. Handlers must be designed accordingly.
6. **Modularity.** Business rules must not depend on HTTP, PostgreSQL, or Tokio implementation details.
7. **Observability by design.** Every important operation should be measurable and traceable.
8. **Minimal abstractions.** Introduce abstractions when they provide a meaningful boundary, not merely for architectural symmetry.

---

# 2. Technology Stack

| Area | Technology |
|---|---|
| Language | Rust (stable toolchain) |
| Async runtime | Tokio |
| HTTP framework | Axum |
| Dashboard | Leptos, Trunk |
| Serialization | Serde / serde_json |
| Database | PostgreSQL |
| Database access | SQLx |
| Database migrations | SQLx migrations |
| Time | Chrono or time |
| Identifiers | UUID |
| Error handling | thiserror / anyhow |
| Async traits | async-trait |
| Logging and tracing | tracing |
| HTTP tracing | tower-http |
| Metrics | Prometheus |
| Testing | cargo test |
| Benchmarking | Criterion |
| Load testing | k6 |
| Containerization | Docker / Docker Compose |
| CI | GitHub Actions |

Dependency versions should be pinned through Cargo.lock. Use stable Rust and compatible versions of the libraries at implementation time.

---

# 3. High-Level Architecture

## 3.1. Deployment Model

Forge v1 runs as a single application process.

The process contains:

- HTTP API.
- Application services.
- Job dispatcher.
- Worker pool.
- PostgreSQL connection pool.
- Background maintenance tasks.
- Observability endpoints.

The application can run multiple workers concurrently inside one Tokio runtime.

The architecture must avoid assumptions that would prevent running multiple Forge instances in the future, but multi-instance deployment is not a v1 requirement.

## 3.2. Logical Architecture

```text
                 External Clients
                        |
                        v
                 HTTP API (Axum)
                        |
                        v
                Application Layer
                        |
             +----------+----------+
             |                     |
             v                     v
       Job Submission          Job Queries
             |
             v
       Job Repository
             |
             v
          PostgreSQL
             |
             v
        Worker Pool
             |
       +-----+-----+
       |     |     |
       v     v     v
      W1    W2    WN
       |     |     |
       +-----+-----+
             |
             v
       Job Handlers
             |
             v
       Result Storage
```

Observability is cross-cutting and covers the API, application services, database operations, and workers.

## 3.3. Architectural Layers

### Domain

Contains business concepts and rules:

- Job.
- JobStatus.
- JobPriority.
- JobAttempt.
- RetryPolicy.
- JobError.
- Job lifecycle transitions.

Must not depend on:

- Tokio.
- Axum.
- SQLx.
- PostgreSQL.
- HTTP types.

### Application

Contains use cases and orchestration:

- SubmitJob.
- GetJob.
- ListJobs.
- CancelJob.
- RetryJob.
- ExecuteJob.
- RecoverExpiredJobs.

Defines ports (traits) for external dependencies.

### Infrastructure

Contains implementations of application ports:

- PostgreSQL repositories.
- SQLx queries.
- Database transactions.
- Migrations.
- Configuration loading.

### Runtime / API

Contains:

- Axum routes.
- HTTP request and response DTOs.
- Worker execution loops.
- Tokio runtime configuration.
- Dependency composition.
- Graceful shutdown.
- Metrics and tracing initialization.

---

# 4. Cargo Workspace Structure

Use a Cargo workspace with five crates.

```text
forge/
├── crates/
│   ├── forge-domain/
│   │   └── src/
│   │       ├── job/              entity, status, priority, transition
│   │       └── retry/            policy
│   │
│   ├── forge-application/
│   │   └── src/
│   │       ├── job_manager/      JobService (use cases), JobRepository port
│   │       ├── worker/           execution of one attempt, JobHandler port (planned)
│   │       └── test_util.rs      in-memory repository and fixtures
│   │
│   ├── forge-infrastructure/
│   │   ├── src/
│   │   │   └── database/         repository, queries, row_mapping
│   │   └── tests/                tests against real PostgreSQL
│   │
│   ├── forge-server/
│   │   ├── src/
│   │   │   ├── main.rs           composition root
│   │   │   ├── config.rs
│   │   │   ├── dashboard.rs      serves the embedded dashboard
│   │   │   ├── observability.rs  logging; metrics (planned)
│   │   │   ├── shutdown.rs       (planned)
│   │   │   ├── api/              routes, handlers, DTOs, error mapping
│   │   │   └── worker/           pool, worker loop, maintenance (planned)
│   │   ├── tests/                fixtures; API and worker tests (planned)
│   │   └── benches/              job processing benchmarks (planned)
│   │
│   └── forge-dashboard/
│       └── src/                  Leptos app: job list, details, cancel and retry
│
├── migrations/
├── docker/                       Dockerfile (planned)
├── docs/
└── LICENSE                       (planned)
```

Tests and benchmarks live inside a crate: the workspace root is not a package, so Cargo ignores `tests/` and `benches/` there.

Dependency direction:

```text
forge-domain
     ^
     |
forge-application
     ^
     |
     +------------------+
     |                  |
     v                  v
forge-infrastructure  forge-server
                          |
                          v
                  Application services
```

More precisely:

- `forge-domain` has no internal Forge dependencies.
- `forge-application` depends on `forge-domain`.
- `forge-infrastructure` depends on `forge-application` and `forge-domain`.
- `forge-server` depends on all three crates.
- `forge-dashboard` depends on none of them. It runs in the browser and calls the HTTP API; `forge-server` embeds its build output.

The server is the composition root: it creates concrete implementations and injects them into application services.

Do not introduce a separate microservice or binary for workers in v1.

---

# 5. Domain Model

## 5.1. Job Entity

A Job represents one unit of work submitted for asynchronous execution.

Conceptual model:

```rust
pub struct Job {
    pub id: Uuid,
    pub job_type: String,
    pub payload: serde_json::Value,

    pub status: JobStatus,
    pub priority: JobPriority,

    pub attempts: u32,
    pub max_retries: u32,

    pub created_at: DateTime<Utc>,
    pub scheduled_at: DateTime<Utc>,
    pub started_at: Option<DateTime<Utc>>,
    pub completed_at: Option<DateTime<Utc>>,

    pub cancel_requested_at: Option<DateTime<Utc>>,

    pub last_error: Option<String>,
}
```

The final implementation may use separate creation and persistence models rather than exposing every field through one public constructor.

## 5.2. JobStatus

```rust
pub enum JobStatus {
    Pending,
    Running,
    Retrying,
    Completed,
    Failed,
    Cancelled,
}
```

Allowed state transitions:

```text
Pending  --> Running
Retrying --> Running

Running  --> Completed
Running  --> Retrying     automatic retry: retryable failure, timeout or lost attempt, retries remain
Running  --> Retrying     interrupted by shutdown, whatever the retry limit
Running  --> Failed       no retries remain, or non-retryable failure

Failed   --> Retrying     manual retry

Pending / Running / Retrying --> Cancelled
```

Additional rules:

- Completed, Failed, and Cancelled are terminal states: Forge never leaves them on its own. Only Failed can be left, through a manual retry.
- An attempt that fails retryably, times out or is lost moves the job from Running directly to Retrying if retries remain, otherwise to Failed.
- An automatic retry gets a future `scheduled_at` from the RetryPolicy. A manual retry is scheduled immediately.
- A running job is cancelled cooperatively: it stays Running until its handler stops, then becomes Cancelled.
- A completed job cannot be cancelled.

State transitions must be validated in application/domain logic, not scattered across HTTP handlers.

An API-triggered transition is written only if the job's status and `attempts` have not changed since it was read. Status alone is not enough: a Retrying job may have run and failed back to Retrying in between. If either changed, the job is read again and the transition is decided again. Otherwise a cancel could overwrite a job that a worker claimed in between.

## 5.3. JobPriority

```rust
pub enum JobPriority {
    Low,
    Normal,
    High,
    Critical,
}
```

Priority ordering:

```text
Critical > High > Normal > Low
```

Within the same priority, older scheduled jobs should be preferred.

v1 uses strict priority with FIFO within each priority. A low-priority job can therefore wait indefinitely while higher-priority work alone keeps every worker busy. This is accepted for v1 and made visible through the wait metrics in 11.2. Fair scheduling can be added later without changing the API.

## 5.4. JobAttempt

A separate entity representing one execution attempt.

Fields:

- id
- job_id
- attempt_number
- worker_id
- started_at
- finished_at
- outcome
- error_message
- duration_ms

Attempt outcomes:

- Completed.
- Failed.
- TimedOut.
- Cancelled.
- Lost: the lease expired before the worker recorded an outcome.
- Interrupted: stopped by a graceful shutdown.

Every execution attempt must have an associated record. The record is created when the attempt starts, so an attempt lost to a crash is recorded too.

## 5.5. RetryPolicy

```rust
pub struct RetryPolicy {
    pub max_retries: u32,
    pub initial_delay: Duration,
    pub max_delay: Duration,
    pub multiplier: f64,
    pub jitter: bool,
}
```

Example:

```text
Initial delay: 1 second
Multiplier: 2
Maximum delay: 30 seconds
Jitter: enabled

Attempt 1 -> Retry after ~1s
Attempt 2 -> Retry after ~2s
Attempt 3 -> Retry after ~4s
Attempt 4 -> Retry after ~8s
```

`Job.attempts` counts attempts started, including those lost to a crash. After a retryable failure, a timeout or a lost attempt, the job is retried while `attempts <= max_retries`, so `max_retries = 3` allows up to 4 automatic attempts.

Each job type has its own RetryPolicy (see 6.1). Its `max_retries` is only the default for new jobs: the value is copied to `Job.max_retries` at submission, and workers read it from the job.

The delay is capped at `max_delay`.

Jitter must be applied to avoid synchronized retries.

The system must distinguish retryable and non-retryable errors.

---

# 6. Job Execution Architecture

## 6.1. Job Handler

A handler implements the logic for a particular job type.

Conceptual interface:

```rust
#[async_trait]
pub trait JobHandler: Send + Sync {
    async fn handle(
        &self,
        context: JobContext,
        payload: serde_json::Value,
    ) -> Result<serde_json::Value, JobError>;
}
```

The handler registry maps job types to handler implementations.

Example:

```text
"document.generate" -> DocumentGenerationHandler
"image.resize"      -> ImageResizeHandler
"report.export"     -> ReportExportHandler
```

Handlers are registered statically during application startup.

Registration also declares the settings of the job type:

- Timeout of one attempt.
- RetryPolicy: retry delays and the default `max_retries`.

A setting that is not declared falls back to the global default from configuration. These settings live in code and are not stored with the job, so a deploy that changes them also affects jobs already queued. Only `max_retries` is stored per job.

Unknown job types must be rejected during submission. A deploy can still remove a handler while its jobs are queued: when such a job is claimed, the attempt fails as non-retryable with an error naming the missing job type.

Handler implementations must be safe to call concurrently.

The `JobContext` provides:

- Job ID.
- Attempt number.
- Cancellation token.
- Execution deadline.
- Tracing context.

The handler must cooperate with cancellation. The engine cannot forcibly stop arbitrary Rust code running inside a task.

## 6.2. Worker Pool

Configuration:

```rust
pub struct WorkerConfig {
    pub concurrency: usize,
    pub poll_interval: Duration,
    pub lease_duration: Duration,
    pub grace_period: Duration,
}
```

Responsibilities:

1. Claim an available job.
2. Create an execution context.
3. Execute the appropriate handler.
4. Capture the result or error.
5. Persist the attempt outcome.
6. Update the job state.
7. Continue processing.

Workers must have a fixed concurrency limit.

The number of concurrent executions must never exceed the configured limit.

## 6.3. Job Claiming

PostgreSQL is the source of truth.

Workers claim jobs using transactional row locking.

Conceptual SQL:

```sql
SELECT *
FROM jobs
WHERE status IN ('pending', 'retrying')
  AND scheduled_at <= NOW()
ORDER BY priority DESC, scheduled_at ASC, created_at ASC
FOR UPDATE SKIP LOCKED
LIMIT 1;
```

The selected job must be transitioned to Running within the same transaction.

The transaction must also assign:

- worker_id
- started_at
- lease_expires_at

It must also increment `attempts` and insert the `job_attempts` row with `attempt_number` equal to the new value.

This prevents multiple workers from claiming the same job simultaneously.

For v1, workers poll PostgreSQL at a configurable interval.

Do not introduce Redis or a separate in-memory queue as the source of truth.

A bounded Tokio channel may be used for internal coordination, but it must not be responsible for durable job storage.

## 6.4. Lease and Recovery

A running job has a lease expiration timestamp.

While a handler runs, its worker renews the lease every third of `lease_duration`: every 20 seconds with the default 60-second lease. Renewal is required, because a job may legally run longer than one lease. It stops when the grace period after the attempt's timeout ends (see 9.3), so a hung handler cannot hold a job forever.

If the process crashes or stops renewing the lease, the attempt is lost and the job becomes eligible for recovery.

A worker can lose its lease and still finish later. Every write a worker makes for a job (lease renewal, result, failure) must therefore succeed only if the job is still `running` and `attempts` still equals the attempt number the worker started with. Checking `worker_id` is not enough, because the same worker may have claimed the job again. A worker whose write is rejected must signal cancellation to the handler and discard the result.

A maintenance task periodically identifies expired leases.

Recovery rules:

- If cancellation was requested, transition the job to Cancelled.
- Otherwise, if retries remain, transition it to Retrying.
- Otherwise transition it to Failed.
- Record the attempt with outcome Lost.
- Recover only jobs that are still `running` with an expired lease at the moment of the write.
- Do not silently discard the job.

Lease renewal, expiration and recovery are all part of v1.

---

# 7. Database Design

PostgreSQL is the authoritative persistence layer.

## 7.1. jobs

| Column | Type | Description |
|---|---|---|
| id | UUID | Primary key |
| job_type | VARCHAR(128) | Handler identifier |
| payload | JSONB | Input payload |
| status | VARCHAR(32) | Current state |
| priority | SMALLINT | Priority |
| attempts | INTEGER | Attempts started, including crashed ones; equals the latest `attempt_number` |
| max_retries | INTEGER | Automatic retries allowed after the first attempt |
| scheduled_at | TIMESTAMPTZ | Next execution time |
| created_at | TIMESTAMPTZ | Creation timestamp |
| started_at | TIMESTAMPTZ | Last execution start |
| completed_at | TIMESTAMPTZ NULL | When the job became Completed, Failed or Cancelled; cleared by a manual retry |
| cancel_requested_at | TIMESTAMPTZ NULL | When cancellation of a running job was requested |
| worker_id | UUID NULL | Current worker |
| lease_expires_at | TIMESTAMPTZ NULL | Lease expiration |
| idempotency_key | VARCHAR(255) NULL | Client-chosen submission key, unique across all jobs |
| last_error | TEXT NULL | Last execution error |
| result | JSONB NULL | Execution result |

## 7.2. job_attempts

| Column | Type | Description |
|---|---|---|
| id | UUID | Primary key |
| job_id | UUID | Foreign key |
| attempt_number | INTEGER | Attempt sequence |
| worker_id | UUID | Worker identifier |
| started_at | TIMESTAMPTZ | Start time |
| finished_at | TIMESTAMPTZ NULL | End time |
| outcome | VARCHAR(32) | Attempt outcome |
| error_message | TEXT NULL | Error details |
| duration_ms | BIGINT NULL | Execution duration |

## 7.3. Indexes

Required indexes:

```sql
CREATE INDEX ix_jobs_pending
ON jobs (priority DESC, scheduled_at, created_at)
WHERE status IN ('pending', 'retrying');

CREATE INDEX ix_jobs_status_created
ON jobs (status, created_at DESC);

CREATE INDEX ix_jobs_lease
ON jobs (lease_expires_at)
WHERE status = 'running';

CREATE INDEX ix_job_attempts_job_id
ON job_attempts (job_id, attempt_number);

CREATE UNIQUE INDEX ux_jobs_idempotency
ON jobs (idempotency_key)
WHERE idempotency_key IS NOT NULL;
```

Indexes should be validated with `EXPLAIN ANALYZE` against realistic data.

---

# 8. API Specification

Base path: `/api/v1`

All API requests and responses use JSON.

## 8.1. Submit Job

`POST /api/v1/jobs`

Request:

```json
{
  "type": "document.generate",
  "payload": {
    "document_id": "123",
    "format": "pdf"
  },
  "priority": "normal",
  "max_retries": 3,
  "scheduled_at": null
}
```

Optional header:

```text
Idempotency-Key: unique-client-generated-value
```

Response: `202 Accepted`

```json
{
  "id": "uuid",
  "status": "pending",
  "created_at": "2026-11-06T10:00:00Z"
}
```

Validation:

- Job type must be registered.
- Payload must be valid JSON.
- Payload size must not exceed configured limits.
- `max_retries` must not exceed `FORGE_JOB_MAX_RETRIES_LIMIT`.
- Idempotency key must not already belong to a job with a different type or payload.

If `max_retries` is omitted, the default of the job type applies, then `FORGE_JOB_DEFAULT_MAX_RETRIES`.

When the idempotency key already belongs to a job:

- If the job type and payload match, no job is created. The response is `202 Accepted` with the existing job's id and current status, even if that job has failed. Running it again takes a manual retry.
- If either differs, the response is `409 Conflict`.
- Payloads are compared as JSON values, so key order and whitespace do not matter.
- Other fields are not compared. An omitted `scheduled_at` or `max_retries` is stored as its default at that moment, so an honest resend could look different.
- Of several simultaneous submissions with the same key, one creates the job (the unique index decides) and the others are handled as above.

A key stays in use as long as its job exists. v1 never deletes jobs.

## 8.2. Get Job

`GET /api/v1/jobs/{id}`

Response: `200 OK`

Returns:

- Job metadata.
- Current status.
- Attempt count.
- Scheduling information.
- Result if completed.
- Last error if failed.
- Cancellation request time, if any.

## 8.3. List Jobs

`GET /api/v1/jobs`

Query parameters:

- status
- type
- priority
- limit
- offset
- created_after
- created_before

Default limit: 50.

Maximum limit: 100.

Ordering: newest first.

## 8.4. Cancel Job

`POST /api/v1/jobs/{id}/cancel`

Rules:

- Pending and Retrying jobs can be cancelled immediately.
- For a Running job the request is stored in `cancel_requested_at` and the job stays Running. The worker sees the request when it renews its lease and signals the handler, so the signal can take up to one renewal interval.
- The job becomes Cancelled once the handler stops, or is dropped after the grace period (see 9.3).
- If the handler completes successfully before it notices the request, the job becomes Completed.
- If the attempt fails, times out or is lost after the request, the job becomes Cancelled and is not retried.
- Repeating the request for a Running job has no further effect.
- Terminal jobs cannot be cancelled.

Response: `202 Accepted` when cancellation is requested.

## 8.5. Retry Job

`POST /api/v1/jobs/{id}/retry`

Rules:

- Only Failed jobs can be manually retried.
- Attempts counter is preserved. The retry always grants one attempt; after it, the usual `attempts <= max_retries` rule decides whether automatic retries follow. With `max_retries = 3`, a job that failed after 4 attempts gets one more, while a job that failed after 1 gets one more and up to 2 automatic retries.
- The job is scheduled immediately, without a retry delay.
- A new execution attempt is created when execution starts.
- Retry must not create a second Job entity.

Response: `202 Accepted`.

## 8.6. Health Endpoints

`GET /health/live`

Checks whether the process is alive.

`GET /health/ready`

Checks whether required dependencies are available, including PostgreSQL.

`GET /metrics`

Exposes Prometheus metrics.

---

# 9. Reliability Requirements

## 9.1. Delivery Semantics

Forge guarantees at-least-once execution attempts, not exactly-once business effects.

A process crash after a handler completes but before its result is committed may result in re-execution.

Therefore, handlers must be idempotent where their side effects require it.

## 9.2. Failure Handling

Failures are classified as:

- Retryable.
- Non-retryable.
- Timeout.
- Cancellation.
- Internal execution failure.

Each is handled as follows:

- Retryable failures, timeouts and lost attempts follow the RetryPolicy until the retry limit is used up. A timeout is retried because it carries no verdict from the handler.
- Non-retryable failures transition directly to Failed.
- Cancellation transitions to Cancelled.
- An internal execution failure, such as a panic, records no outcome. Its attempt becomes lost and is recovered as described in 9.4.

## 9.3. Timeouts

Every attempt has a timeout, declared by its job type or taken from `FORGE_JOB_DEFAULT_TIMEOUT_SECONDS`.

When an attempt has to stop, because of a timeout or a cancellation request:

1. The worker signals the handler and waits for the grace period, 10 seconds by default.
2. If the handler is still running, the worker drops it. Async code then stops at its next `.await`.
3. The worker records the attempt outcome: TimedOut or Cancelled.

A handler that completes successfully within the grace period still completes the job. The lease is renewed until the grace period ends.

The system must document that code that never reaches an `.await` cannot be stopped and may continue consuming resources after the grace period. Hard process isolation is outside v1.

## 9.4. Panic Handling

Worker execution must be isolated so that a panic in one handler does not silently terminate the entire worker pool.

A supervisor must detect terminated worker tasks and restart them where appropriate.

The current job must be recovered through normal lease expiration and recovery mechanisms.

## 9.5. Graceful Shutdown

On a stop signal:

1. Workers stop claiming jobs. The API stops accepting connections and finishes requests already in progress.
2. Running handlers get 30 seconds by default to finish normally.
3. Handlers still running are stopped as described in 9.3: signal, grace period, drop.
4. Their attempts are recorded as Interrupted and their jobs go back to the queue.

A job handed back this way becomes Retrying, due immediately, even if its retry limit is used up: a deploy must never fail a job. The attempt still counts in `attempts`. If cancellation was requested, the job becomes Cancelled instead.

With default settings shutdown takes up to 40 seconds. The container stop timeout must be longer than that, otherwise the process is killed and its jobs are recovered as lost.

---

# 10. Configuration

Configuration is loaded from environment variables.

Example:

```env
FORGE_HTTP_HOST=127.0.0.1
FORGE_HTTP_PORT=8080

DATABASE_URL=postgres://postgres:postgres@localhost:5432/forge

FORGE_WORKER_CONCURRENCY=4
FORGE_WORKER_POLL_INTERVAL_MS=500
FORGE_WORKER_LEASE_DURATION_SECONDS=60
FORGE_WORKER_GRACE_PERIOD_SECONDS=10
FORGE_SHUTDOWN_TIMEOUT_SECONDS=30

FORGE_JOB_DEFAULT_MAX_RETRIES=3
FORGE_JOB_MAX_RETRIES_LIMIT=20
FORGE_JOB_DEFAULT_TIMEOUT_SECONDS=300
FORGE_JOB_DEFAULT_RETRY_INITIAL_DELAY_SECONDS=1
FORGE_JOB_DEFAULT_RETRY_MAX_DELAY_SECONDS=30
FORGE_JOB_MAX_PAYLOAD_SIZE_BYTES=1048576

FORGE_LOG_LEVEL=info
FORGE_METRICS_ENABLED=true
```

The default host is `127.0.0.1`, because the API has no authentication. A container must set `FORGE_HTTP_HOST=0.0.0.0` itself.

`DATABASE_URL` has no `FORGE_` prefix because sqlx-cli reads the same variable.

The `FORGE_JOB_DEFAULT_*` values apply to job types that do not declare their own. The default multiplier is 2 with jitter enabled; these two are not configurable through the environment.

Configuration must be validated at application startup.

Invalid configuration must prevent the application from starting.

---

# 11. Observability

## 11.1. Logging

Use structured logging through `tracing`.

Every job-related log event should include:

- job_id
- job_type
- worker_id
- attempt_number

Never log complete job payloads by default.

## 11.2. Metrics

Required metrics:

| Metric | Type |
|---|---|
| forge_jobs_submitted_total | Counter |
| forge_jobs_completed_total | Counter |
| forge_jobs_failed_total | Counter |
| forge_jobs_retried_total | Counter |
| forge_jobs_cancelled_total | Counter |
| forge_jobs_execution_duration_seconds | Histogram |
| forge_jobs_queue_wait_seconds | Histogram |
| forge_jobs_oldest_due_age_seconds | Gauge |
| forge_workers_active | Gauge |
| forge_workers_total | Gauge |
| forge_jobs_pending | Gauge |
| forge_jobs_running | Gauge |
| forge_job_claim_errors_total | Counter |

`forge_jobs_queue_wait_seconds` measures the time from `scheduled_at` to claim, so deliberately delayed jobs do not count as waiting. It only covers claimed jobs, so `forge_jobs_oldest_due_age_seconds` reports how long the oldest unclaimed due job has been waiting. Both are labelled by priority.

Avoid job IDs and other unbounded values as metric labels.

## 11.3. Distributed Tracing

Create spans for:

- HTTP request.
- Job submission.
- Job claiming.
- Job execution.
- Database persistence.
- Retry scheduling.

Propagate trace context from job submission to execution where practical.

---

# 12. Testing Strategy

## 12.1. Unit Tests

Domain tests:

- Valid and invalid state transitions.
- Retry delay calculation.
- Priority ordering.
- Error classification.

Application tests:

- Job submission.
- Manual retry.
- Cancellation.
- Execution orchestration.

## 12.2. Integration Tests

Use a real PostgreSQL instance, preferably through Testcontainers or Docker Compose.

Test:

- Job persistence.
- Concurrent claiming.
- Duplicate idempotency keys: matching, conflicting and simultaneous submissions.
- Transaction rollback.
- Lease expiration.
- Job recovery.
- API responses.

## 12.3. Concurrency Tests

Verify:

- No job is claimed by two workers simultaneously.
- Configured concurrency is respected.
- Cancellation signals reach handlers.
- A worker that lost its lease cannot overwrite a newer attempt.
- A job that runs longer than one lease is not claimed twice.
- Worker panics do not kill the whole pool.
- Graceful shutdown lets short jobs finish and hands long ones back without failing them.

## 12.4. Performance Tests

Benchmark:

1. Job submission throughput.
2. Job claiming throughput.
3. Job execution throughput.
4. Database overhead.
5. Memory usage under sustained load.
6. Latency under burst traffic.

Performance results must include hardware, software versions, configuration, and workload details.

---

# 13. Non-functional Requirements

| Requirement | Target |
|---|---|
| Runtime | Stable Rust |
| Deployment | Single process |
| Persistence | PostgreSQL |
| Worker concurrency | Configurable |
| Queue | Durable database-backed |
| Job execution | At-least-once |
| API | REST / JSON |
| Payload size | Configurable, 1 MB default |
| Graceful shutdown | Required |
| Structured logging | Required |
| Metrics | Prometheus |
| Tests | Unit + Integration |
| CI | Build, format, lint, tests |

Performance targets are not contractual in v1. Establish baselines before setting throughput or latency goals.

---

# 14. Definition of Done — v1

Forge v1 is considered complete when:

- [ ] Jobs can be submitted through REST API.
- [ ] Job metadata is persisted in PostgreSQL.
- [ ] Multiple workers execute jobs concurrently.
- [ ] Worker concurrency is bounded.
- [ ] Job lifecycle transitions are validated.
- [ ] Failed jobs support retry with exponential backoff.
- [ ] Non-retryable errors are handled correctly.
- [ ] Running jobs support cooperative cancellation.
- [ ] Expired job leases are recovered.
- [ ] Idempotency keys are supported.
- [ ] Application restart does not lose accepted jobs.
- [ ] Graceful shutdown works.
- [ ] Metrics and structured logs are available.
- [ ] Integration and concurrency tests pass.
- [ ] Docker Compose starts the complete application.
- [ ] README explains architecture and operational behavior.
- [ ] Performance benchmarks are documented.

---

# 15. Future Roadmap

Potential v2 features:

- Multiple Forge instances.
- Distributed worker execution.
- Worker registration and heartbeats.
- Rate limiting.
- Advanced priority scheduling.
- Job dependencies and workflows.
- Scheduled recurring jobs.
- Dead Letter Queue management API.
- Full dashboard: graphs, counters, workers page, filters, bulk actions.
- Pluggable storage backends.
- Message broker integration.
- Advanced admission control.

These features must not complicate the initial implementation.

---

# 16. Implementation Philosophy

Forge is both a software engineering project and a Rust learning project.

Each milestone should introduce a limited number of new Rust concepts.

The implementation should favor:

- Idiomatic Rust.
- Explicit error handling.
- Ownership over unnecessary cloning.
- Compile-time guarantees.
- Small, composable modules.
- Clear trait boundaries.
- Measurable performance.
- Thorough tests.

The goal is not to maximize abstraction or minimize lines of code.

The goal is to build a reliable, understandable, and measurable job processing engine while developing a deep understanding of Rust.