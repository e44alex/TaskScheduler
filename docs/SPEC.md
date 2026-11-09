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
- Web dashboard.
- Dynamic plugin loading.
- Message broker integration (Kafka, RabbitMQ, NATS).
- Distributed scheduling.
- Workflow orchestration and DAG execution.
- Exactly-once execution guarantees.
- Dynamic worker autoscaling.
- Arbitrary user-defined code execution.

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

Use a Cargo workspace with four crates.

```text
forge/
│
├── Cargo.toml
├── Cargo.lock
├── rust-toolchain.toml
├── rustfmt.toml
├── .gitignore
├── .env.example
├── README.md
├── LICENSE
│
├── crates/
│   │
│   ├── forge-domain/
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── job/
│   │       │   ├── mod.rs
│   │       │   ├── entity.rs
│   │       │   ├── status.rs
│   │       │   ├── priority.rs
│   │       │   └── error.rs
│   │       └── retry/
│   │           ├── mod.rs
│   │           └── policy.rs
│   │
│   ├── forge-application/
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── ports/
│   │       │   ├── mod.rs
│   │       │   ├── job_repository.rs
│   │       │   └── job_handler.rs
│   │       ├── jobs/
│   │       │   ├── mod.rs
│   │       │   ├── submit.rs
│   │       │   ├── get.rs
│   │       │   ├── list.rs
│   │       │   ├── cancel.rs
│   │       │   └── retry.rs
│   │       └── worker/
│   │           ├── mod.rs
│   │           └── execute.rs
│   │
│   ├── forge-infrastructure/
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── postgres/
│   │       │   ├── mod.rs
│   │       │   ├── repository.rs
│   │       │   ├── queries.rs
│   │       │   └── row_mapping.rs
│   │       └── migrations/
│   │
│   └── forge-server/
│       ├── Cargo.toml
│       └── src/
│           ├── main.rs
│           ├── bootstrap.rs
│           ├── config.rs
│           ├── shutdown.rs
│           ├── api/
│           │   ├── mod.rs
│           │   ├── routes.rs
│           │   ├── jobs.rs
│           │   └── dto.rs
│           ├── worker/
│           │   ├── mod.rs
│           │   ├── pool.rs
│           │   ├── worker.rs
│           │   └── maintenance.rs
│           └── observability/
│               ├── mod.rs
│               ├── logging.rs
│               └── metrics.rs
│
├── migrations/
│   └── 0001_initial_schema.sql
│
├── tests/
│   ├── api_tests.rs
│   └── worker_tests.rs
│
├── benches/
│   └── job_processing.rs
│
└── docker/
    └── Dockerfile
```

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
                  +----------+
                  | Pending  |
                  +----------+
                       |
                       v
                  +----------+
             +--->| Running  |<---+
             |    +----------+    |
             |       |            |
             |       +----------+ |
             |       |          | |
             |       v          v |
             |  Completed    Failed
             |                  |
             |                  v
             |              Retrying
             |                  |
             +------------------+
                               
Pending / Running / Retrying
             |
             v
         Cancelled
```

Additional rules:

- Completed, Failed, and Cancelled are terminal states.
- A failed attempt may transition to Retrying if retries remain.
- A retry must have a future `scheduled_at`.
- A running job may be cancelled cooperatively.
- A completed job cannot be cancelled.
- A failed job may be manually retried through the API.

State transitions must be validated in application/domain logic, not scattered across HTTP handlers.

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

Priority scheduling must not create unbounded starvation for low-priority jobs. For v1, implement priority ordering with FIFO within each priority. Fair scheduling can be improved later.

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

Every execution attempt must have an associated record.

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

Unknown job types must be rejected during submission.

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

This prevents multiple workers from claiming the same job simultaneously.

For v1, workers poll PostgreSQL at a configurable interval.

Do not introduce Redis or a separate in-memory queue as the source of truth.

A bounded Tokio channel may be used for internal coordination, but it must not be responsible for durable job storage.

## 6.4. Lease and Recovery

A running job has a lease expiration timestamp.

If the process crashes or stops updating the lease, the job becomes eligible for recovery.

A maintenance task periodically identifies expired leases.

Recovery rules:

- If retries remain, transition the job to Retrying.
- Otherwise transition it to Failed.
- Record the interrupted attempt.
- Do not silently discard the job.

For v1, implement lease expiration and recovery.

Heartbeat renewal for long-running jobs should be implemented as part of the worker lifecycle.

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
| attempts | INTEGER | Completed/started attempts counter |
| max_retries | INTEGER | Retry limit |
| scheduled_at | TIMESTAMPTZ | Next execution time |
| created_at | TIMESTAMPTZ | Creation timestamp |
| started_at | TIMESTAMPTZ | Last execution start |
| completed_at | TIMESTAMPTZ | Final completion |
| worker_id | UUID NULL | Current worker |
| lease_expires_at | TIMESTAMPTZ NULL | Lease expiration |
| idempotency_key | VARCHAR(255) NULL | Submission key |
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
- Retry count must be within configured limits.
- Idempotency key must not conflict with a different submission.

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
- Running jobs receive a cancellation signal.
- Terminal jobs cannot be cancelled.
- Cancellation is cooperative.

Response: `202 Accepted` when cancellation is requested.

## 8.5. Retry Job

`POST /api/v1/jobs/{id}/retry`

Rules:

- Only Failed jobs can be manually retried.
- Attempts counter is preserved.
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

Retryable failures follow the configured RetryPolicy.

Non-retryable failures transition directly to Failed.

## 9.3. Timeouts

Every job execution has a configurable timeout.

A timeout triggers cooperative cancellation.

The engine must record the timeout as an attempt outcome.

The system must document that non-cooperative handlers may continue consuming resources after a timeout signal. Hard process isolation is outside v1.

## 9.4. Panic Handling

Worker execution must be isolated so that a panic in one handler does not silently terminate the entire worker pool.

A supervisor must detect terminated worker tasks and restart them where appropriate.

The current job must be recovered through normal lease expiration and recovery mechanisms.

---

# 10. Configuration

Configuration is loaded from environment variables.

Example:

```env
FORGE_HTTP_HOST=0.0.0.0
FORGE_HTTP_PORT=8080

FORGE_DATABASE_URL=postgres://forge:forge@localhost:5432/forge

FORGE_WORKER_CONCURRENCY=4
FORGE_WORKER_POLL_INTERVAL_MS=500
FORGE_WORKER_LEASE_DURATION_SECONDS=60

FORGE_JOB_DEFAULT_MAX_RETRIES=3
FORGE_JOB_DEFAULT_TIMEOUT_SECONDS=300
FORGE_JOB_MAX_PAYLOAD_SIZE_BYTES=1048576

FORGE_LOG_LEVEL=info
FORGE_METRICS_ENABLED=true
```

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
| forge_workers_active | Gauge |
| forge_workers_total | Gauge |
| forge_jobs_pending | Gauge |
| forge_jobs_running | Gauge |
| forge_job_claim_errors_total | Counter |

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
- Duplicate idempotency keys.
- Transaction rollback.
- Lease expiration.
- Job recovery.
- API responses.

## 12.3. Concurrency Tests

Verify:

- No job is claimed by two workers simultaneously.
- Configured concurrency is respected.
- Cancellation signals reach handlers.
- Worker panics do not kill the whole pool.
- Graceful shutdown behaves correctly.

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
- Dashboard.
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