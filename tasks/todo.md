# Forge v1 tasks

Order, dependencies and reasons: [plan.md](plan.md). Section numbers refer to [docs/SPEC.md](../docs/SPEC.md).

Every task ends with these passing, on top of its own **Verify** step:

```sh
cargo +nightly fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace   # needs Postgres: docker compose up -d --wait
```

When a task removes a mismatch listed in `CLAUDE.md` under "Spec versus code", delete it from that list.

## Phase 1: match the spec

### [ ] 1. CI passes and runs the Postgres tests

- [ ] All files are formatted, in a commit of their own.
- [ ] The CI test job has a Postgres 18 service and `DATABASE_URL`.
- [x] The header comment in `pg_job_repository.rs` no longer says the tests are ignored.

**Left (checked 2026-12-31):** format again, 8 files changed since the last run; pin the image to `postgres:18`; give
the test step `DATABASE_URL`, the only variable the tests read; move `POSTGRES_DB` from the test step to the service.

**Verify:** the three commands above pass locally, and the CI run on GitHub passes. **Files:**
`.github/workflows/ci.yml`, `crates/forge-infrastructure/tests/pg_job_repository.rs`, formatting only in 8 others.

### [x] 2. Listen on 127.0.0.1 by default

- [x] Without `FORGE_HTTP_HOST` the server listens on `127.0.0.1` only.
- [x] `.env.example` and the README table show the new default.

**Verify:** start the server without the variable; the startup log shows `127.0.0.1:8080`. **Files:**
`crates/forge-server/src/config.rs`, `.env.example`, `README.md`.

### [ ] 3. Job payload is a JSON value (§5.1)

- [x] `Job.payload` and `NewJob.payload` are `serde_json::Value`.
- [ ] `MappingError::InvalidPayload` and the conversions to and from text are gone.

**Left (checked 2026-12-31):** the unused `InvalidPayload` variant; the conversion to text and back when
`row_mapping.rs` reads a row; a nested payload in the round-trip test, which passes with a flat one.

**Verify:** the Postgres round-trip test passes with a nested payload. **Files:** `job/entity.rs`, `job_manager/mod.rs`,
`row_mapping.rs`, `dto.rs`, and the `Job` literals in tests.

### [ ] 4. Retry limit: default 3, maximum 20 (§8.1, §10)

- [ ] A submission without `max_retries` gets `FORGE_JOB_DEFAULT_MAX_RETRIES`; an explicit 0 stays 0.
- [ ] A value above `FORGE_JOB_MAX_RETRIES_LIMIT` returns 422 with a clear error.
- [ ] Startup fails if the default is above the limit.

**Verify:** router tests for omitted, 0, 20 and 21. **Files:** `config.rs`, `main.rs`, `job_manager/mod.rs`, `dto.rs`,
`api/error.rs`.

### [ ] 5. Schema and `Job` know cancellation requests and the new outcomes (§5.4, §7.1)

- [ ] A new migration adds `jobs.cancel_requested_at` and allows the outcomes `lost` and `interrupted`. `0001` is
  unchanged.
- [ ] `Job.cancel_requested_at` is stored, read, and returned by the API.

**Verify:** the migration applies to an empty database and to one already at `0001`; the round-trip test covers the new
field. **Files:** `migrations/0002_*.sql`, `job/entity.rs`, `queries.rs`, `row_mapping.rs`, `repository.rs`, `dto.rs`,
and the `Job` literals in tests.

### [ ] 6. Cancel and retry cannot overwrite a changed job (§5.2)

- [ ] An API write succeeds only if `status` and `attempts` are unchanged since the read; otherwise the service reads
  again and decides again.
- [ ] Cancelling sets `completed_at`.
- [ ] The in-memory repository applies the same guard.

**Verify:** a Postgres test changes the job between read and write and sees the write rejected; a service test sees the
second decision. **Files:** `job/transition.rs`, `job_manager/mod.rs`, `job_manager/repository.rs`, `test_util.rs`,
`database/repository.rs`, `queries.rs`.

### [ ] 7. Retry policy calculates delays (§5.5)

- [ ] Delays are `Duration` and follow `initial_delay × multiplier^(attempt − 1)`, capped at `max_delay`.
- [ ] Jitter takes its random value as an argument, so the domain stays free of randomness.

**Verify:** unit tests reproduce the example in §5.5 and check that very large attempt numbers stay at the cap.
**Files:** `retry/policy.rs`, fixtures in `worker/execute.rs`.

### Checkpoint A

- [ ] Only features not built yet remain in the CLAUDE.md "Spec versus code" list, plus `handle_job`, which task 11
  replaces.
- [ ] Review before Phase 2, including which handlers ship in v1.

## Phase 2: one job runs end to end

### [ ] 8. Handlers and their registry (§6.1)

- [ ] `JobHandler`, `JobContext` and `JobError` exist; an error says whether it is retryable.
- [ ] Each registration carries a job type's timeout and retry policy. What it omits comes from the
  `FORGE_JOB_DEFAULT_*` settings.
- [ ] Submitting an unknown job type returns 422; `demo.sleep` is registered at startup.

**Verify:** registry unit tests; router tests for a known and an unknown type. **Files:** `worker/handler.rs`,
`worker/registry.rs`, `job_manager/mod.rs`, `config.rs`, `main.rs`, `forge-server/src/handlers/`.

### [ ] 9. Claim a job (§6.3)

- [ ] One transaction picks the next due job, makes it Running, increments `attempts`, sets the worker and lease, and
  inserts the `job_attempts` row.
- [ ] Order is priority, then `scheduled_at`, then `created_at`. Jobs that are not due are never claimed.

**Verify:** a Postgres test runs many claims at once and finds no job claimed twice. **Files:** `job/transition.rs`,
`job_manager/repository.rs`, `database/repository.rs`, `queries.rs`, `test_util.rs`.

### [ ] 10. Record how an attempt ended (§5.2, §5.5, §6.4)

- [ ] The outcome and the job change commit together: Completed with its result, Retrying with a delay, or Failed.
- [ ] The write is rejected if the job is no longer Running or `attempts` has moved on.
- [ ] Leaving Running clears the worker and lease; the result is returned by `GET /jobs/{id}`.

**Verify:** Postgres tests for each ending, for a superseded attempt, and for a rollback that leaves both tables
unchanged. **Files:** `job/transition.rs`, `job_manager/repository.rs`, `database/repository.rs`, `queries.rs`,
`row_mapping.rs`, `dto.rs`.

### [ ] 11. One worker runs jobs (§6.2)

- [ ] The server claims due jobs, runs the handler and records the ending, waiting `FORGE_WORKER_POLL_INTERVAL_MS` when
  idle.
- [ ] A queued job whose handler no longer exists fails as non-retryable, naming the job type.
- [ ] `handle_job` is gone.

**Verify:** start the server and submit three `demo.sleep` jobs: one succeeds, one always fails with `max_retries = 2`
and ends Failed after 3 attempts, one is scheduled for later and waits. **Files:** `worker/execute.rs`,
`forge-server/src/worker/`, `config.rs`, `main.rs`.

### Checkpoint B

- [ ] A job goes from submission to Completed over HTTP.
- [ ] For every job, `attempts` equals its number of `job_attempts` rows.
- [ ] Review before Phase 3.

## Phase 3: reliability

### [ ] 12. Worker pool that survives panics (§6.2, §9.4)

- [ ] `FORGE_WORKER_CONCURRENCY` workers run at once, never more.
- [ ] A panicking handler does not stop other workers, and its worker is replaced.

**Verify:** a test records the highest number of handlers running at once; another panics one handler and sees later
jobs complete. **Files:** `forge-server/src/worker/pool.rs`, `config.rs`, `main.rs`.

### [ ] 13. Lease renewal (§6.4)

- [ ] The lease lasts `FORGE_WORKER_LEASE_DURATION_SECONDS` and is renewed every third of that while a handler runs.
- [ ] A rejected renewal signals the handler and discards its result.

**Verify:** with a short lease, a job that runs for several leases never expires; a worker that lost its job stops.
**Files:** `job_manager/repository.rs`, `database/repository.rs`, `queries.rs`, `forge-server/src/worker/`.

### [ ] 14. Recover lost attempts (§6.4)

- [ ] A maintenance task finds Running jobs with an expired lease and records the attempt as Lost.
- [ ] The job becomes Cancelled if that was requested, else Retrying, else Failed when the retry limit is used up.
- [ ] A lease renewed just before the write is left alone.

**Verify:** Postgres tests for the three endings; stop the server with `kill -9` during a job, restart it, and see the
job run again. **Files:** `forge-server/src/worker/maintenance.rs`, `job_manager/repository.rs`,
`database/repository.rs`, `queries.rs`.

### [ ] 15. Timeout and grace period (§9.3)

- [ ] At the timeout the handler is signalled, and dropped if it still runs after `FORGE_WORKER_GRACE_PERIOD_SECONDS`.
  The lease stays renewed until then.
- [ ] The attempt is TimedOut and follows the normal retry rules.
- [ ] A handler that succeeds within the grace period completes the job.

**Verify:** tests with a cooperative handler, one that ignores the signal, and one that finishes just in time.
**Files:** `worker/execute.rs`, `forge-server/src/worker/`, `config.rs`.

### [ ] 16. Cancel a running job (§8.4)

- [ ] Cancelling a Running job returns 202 and stores the request; the job stays Running until the handler ends.
- [ ] The worker sees the request at its next renewal and stops the handler as in task 15.
- [ ] Once requested, a failed, timed-out or lost attempt ends in Cancelled, never in a retry. Success still ends in
  Completed.

**Verify:** a Postgres test stores the request just before a failure is recorded and gets Cancelled; an end-to-end test
cancels a long `demo.sleep`. **Files:** `job/transition.rs`, `job_manager/mod.rs`, `database/repository.rs`,
`queries.rs`, `forge-server/src/worker/`.

### [ ] 17. Graceful shutdown (§9.5)

- [ ] On SIGTERM or Ctrl+C, claiming and new connections stop, and running handlers get
  `FORGE_SHUTDOWN_TIMEOUT_SECONDS`.
- [ ] Handlers still running are stopped as in task 15. Their attempts are Interrupted and their jobs are due again at
  once, even with no retries left.
- [ ] A requested cancellation still ends in Cancelled.

**Verify:** stop the server while one short and one long `demo.sleep` run, both with `max_retries = 0`. The short one
completes; the long one runs again after restart. **Files:** `shutdown.rs`, `main.rs`, `forge-server/src/worker/`,
`config.rs`, `job/transition.rs`.

### Checkpoint C

- [ ] All concurrency tests listed in §12.3 exist and pass.
- [ ] 20 repeated runs of the worker tests show no flaky failure.
- [ ] Review before Phase 4.

## Phase 4: complete the API

### [ ] 18. Idempotency keys (§8.1)

- [ ] A repeated key with the same type and payload returns 202 with the existing job and its current status.
- [ ] A different type or payload returns 409.
- [ ] Simultaneous submissions with one key create one job.

**Verify:** Postgres tests for all three, with payload key order changed in the matching case. **Files:**
`job_manager/mod.rs`, `job_manager/repository.rs`, `database/repository.rs`, `queries.rs`, `api/jobs.rs`,
`api/error.rs`.

### [ ] 19. List filters and priority in responses (§8.2, §8.3)

- [ ] `status`, `type`, `priority`, `created_after` and `created_before` work alone and combined.
- [ ] An invalid filter value returns 400.
- [ ] Job responses include `priority`, which is missing today.

**Verify:** Postgres tests for each filter and one combination; a router test for an invalid value. **Files:** `dto.rs`,
`job_manager/mod.rs`, `job_manager/repository.rs`, `database/repository.rs`, `queries.rs`, `test_util.rs`.

### [ ] 20. Payload size limit (§8.1)

- [ ] A payload above `FORGE_JOB_MAX_PAYLOAD_SIZE_BYTES` returns 413 and creates no job.

**Verify:** router tests just below and just above the limit. **Files:** `config.rs`, `routes.rs`, `main.rs`.

## Phase 5: observability

### [ ] 21. Structured logs and spans (§11.1, §11.3)

- [ ] Every log line about a job carries `job_id`, `job_type`, `worker_id` and `attempt_number` where they exist.
- [ ] HTTP requests, submission, claiming, execution, persistence and retry scheduling have spans.
- [ ] Payloads never appear in logs.

**Verify:** a test captures the logs of one job and checks the fields and the absence of its payload. **Files:**
`observability.rs`, `routes.rs`, `job_manager/mod.rs`, `forge-server/src/worker/`.

### [ ] 22. Metrics endpoint with event metrics (§11.2)

- [ ] `GET /metrics` returns the counters and both histograms in Prometheus format, unless
  `FORGE_METRICS_ENABLED=false`.
- [ ] Queue wait runs from `scheduled_at` to claim and is labelled by priority. No label carries a job id.

**Verify:** a test runs one successful and one failing job and reads the expected values. **Files:** `observability.rs`,
`routes.rs`, `config.rs`, `forge-server/src/worker/`, `api/jobs.rs`.

### [ ] 23. Queue and worker gauges (§11.2)

- [ ] Pending and running jobs, active and total workers, and the age of the oldest due job per priority are reported.

**Verify:** a Postgres test with a due Low job that is never claimed shows its age growing. **Files:**
`observability.rs`, `job_manager/repository.rs`, `database/repository.rs`, `queries.rs`.

### Checkpoint D

- [ ] All API behaviour in §8 and all metrics in §11.2 exist.
- [ ] Review before release work, including who runs migrations in the container.

## Phase 6: release

### [ ] 24. Docker image and complete Compose setup (§14)

- [ ] `docker compose up` on a clean machine starts Postgres and Forge with a migrated database.
- [ ] The container sets `FORGE_HTTP_HOST=0.0.0.0`, the port is published on `127.0.0.1` only, and the stop timeout is
  longer than 40 seconds.

**Verify:** start from an empty volume, run a job, then `docker compose stop` during a long job and see it Interrupted,
not Lost. **Files:** `docker/Dockerfile`, `docker-compose.yml`, `main.rs`, `setup.sh`.

### [ ] 25. Index check and benchmarks (§7.3, §12.4)

- [ ] `EXPLAIN ANALYZE` on a large table shows the claim, list and recovery queries using their indexes.
- [ ] The six measurements in §12.4 are recorded with hardware, versions, configuration and workload.

**Verify:** another person can repeat the numbers from the written steps. **Files:** `crates/forge-server/benches/`, k6
script, `docs/BENCHMARKS.md`.

### [ ] 26. Documentation and Definition of Done (§14)

- [ ] The README covers architecture, configuration, retries, cancellation, shutdown, the trusted-network limit, and
  handlers that cannot be stopped.
- [ ] The CLAUDE.md "Spec versus code" section is empty or removed.
- [ ] Every item in §14 is checked against the running application.

**Verify:** follow the README on a clean checkout. **Files:** `README.md`, `CLAUDE.md`, `docs/SPEC.md`, `LICENSE` if
decided.
