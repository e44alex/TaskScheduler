# Implementation Plan: Forge v1

Source spec: [docs/SPEC.md](../docs/SPEC.md). Terms: [CONTEXT.md](../CONTEXT.md). Task details and progress: [todo.md](todo.md).

## Overview

Bring the existing code in line with the spec, then build a thin path where one worker runs one job end to end, then make that path reliable, then complete the API, observability and packaging. Every task leaves the application working and its tests passing.

## Order

| # | Task | Depends on | Size |
|---|---|---|---|
| | **Phase 1: match the spec** | | |
| 1 | CI passes and runs the Postgres tests | – | S |
| 2 | Listen on 127.0.0.1 by default | – | S |
| 3 | Job payload is a JSON value | 1 | M |
| 4 | Retry limit: default 3, maximum 20 | 1 | M |
| 5 | Schema and `Job` know cancellation requests and the new outcomes | 1 | M |
| 6 | Cancel and retry cannot overwrite a changed job | 5 | M |
| 7 | Retry policy calculates delays | 1 | S |
| | **Phase 2: one job runs end to end** | | |
| 8 | Handlers and their registry | 3, 4, 7 | M |
| 9 | Claim a job | 5 | M |
| 10 | Record how an attempt ended | 7, 9 | M |
| 11 | One worker runs jobs | 8, 10 | M |
| | **Phase 3: reliability** | | |
| 12 | Worker pool that survives panics | 11 | M |
| 13 | Lease renewal | 11 | M |
| 14 | Recover lost attempts | 13 | M |
| 15 | Timeout and grace period | 13 | M |
| 16 | Cancel a running job | 6, 14, 15 | M |
| 17 | Graceful shutdown | 12, 15, 16 | M |
| | **Phase 4: complete the API** | | |
| 18 | Idempotency keys | 3, 8 | M |
| 19 | List filters and priority in responses | 1 | M |
| 20 | Payload size limit | 1 | S |
| | **Phase 5: observability** | | |
| 21 | Structured logs and spans | 17 | M |
| 22 | Metrics endpoint with event metrics | 17 | M |
| 23 | Queue and worker gauges | 22 | S |
| | **Phase 6: release** | | |
| 24 | Docker image and complete Compose setup | 17 | S |
| 25 | Index check and benchmarks | 22, 24 | M |
| 26 | Documentation and Definition of Done | all | S |

Longest chain: 1 → 5 → 9 → 10 → 11 → 13 → 15 → 16 → 17. Tasks 18–20 are outside it and can be done any time after their dependencies, for example as a break from Phase 3.

## Decisions

Made while planning; the spec does not cover them.

- **Guard writes by `status` and `attempts` together.** Status alone misses one case: cancel reads a Retrying job, a worker runs it and it fails back to Retrying, then cancel writes its old copy. The status matches, but the old `attempts` value would overwrite the new one.
- **Decide how a job ends inside the transaction that ends it.** The transaction locks the row and checks `cancel_requested_at` there. Otherwise a request stored just before a failure would be ignored and the job retried.
- **Compare lease and due times with the database clock**, so all workers agree on the time.
- **Build renewal (13) before recovery (14).** The other way round, recovery would take healthy jobs that run longer than 60 seconds.
- **Keep one `JobRepository` port** and add the worker operations to it. There is one adapter and one test double, so splitting it would add files without a benefit.
- **Return 422 for an unknown job type or a `max_retries` above the limit**, the same status the API already returns for an invalid body.
- **Do not store trace context on the job.** Logs and spans carry `job_id`, which is enough to connect submission and execution. The spec asks for propagation only "where practical".

## New Rust topics per phase

The spec asks each milestone to introduce only a few.

| Phase | Topics |
|---|---|
| 1 | `serde_json::Value`, `Duration`, passing randomness in to keep code testable |
| 2 | Async traits as trait objects, SQLx transactions, row locks |
| 3 | Tokio tasks and join handles, cancellation tokens, `select!`, signals |
| 4 | Building SQL queries with optional filters |
| 5 | `tracing` spans across tasks, metric registries |
| 6 | Multi-stage builds, Criterion |

## Risks

| Risk | Impact | Mitigation |
|---|---|---|
| Two workers run one job | High | Task 9 proves claiming with a concurrent test against real Postgres before any worker exists |
| A late result overwrites a newer attempt | High | Task 10 rejects it in the same write; tests cover a superseded attempt |
| The in-memory repository accepts what Postgres rejects | Medium | Claiming, guards and recovery are tested against Postgres; the in-memory one serves service and router tests only |
| Time-based tests are slow or flaky | Medium | Durations come from configuration, so tests use milliseconds and never wait for real defaults |
| Between tasks 11 and 14 a crash leaves jobs Running | Low | Accepted during development; task 14 recovers them, because claims set the lease from the start |

## Open questions

| Question | Needed before | Used unless you decide otherwise |
|---|---|---|
| Which handlers ship in v1? The spec lists only examples. | 8 | One `demo.sleep` handler with a configurable duration and failure, also used for benchmarks |
| Who runs migrations in the container? | 24 | `forge-server` runs them at startup |
| Is MIT the final license? | 26 | No license file is added |

## Related work

A dashboard is being designed separately: [draft](../docs/superpowers/specs/2026-12-30-dashboard-slice-design.md), not approved yet and not part of this plan. If it goes ahead:

- It also changes the default host, so task 2 is done by whichever comes first.
- It keeps its own copy of the job response and a test for the exact field names. Tasks 5, 10 and 19 add response fields and must update both.
- Both change `ci.yml`, `README.md`, `CLAUDE.md` and `docs/SPEC.md`, so do not work on them at the same time in one checkout.

## Definition of Done coverage

| Spec §14 | Tasks |
|---|---|
| Jobs can be submitted through REST API | Exists; 4, 8, 20 complete it |
| Job metadata is persisted | Exists; 3, 5 |
| Multiple workers run concurrently, concurrency is bounded | 12 |
| Lifecycle transitions are validated | 6, 10 |
| Retry with exponential backoff | 7, 10 |
| Non-retryable errors | 8, 10 |
| Cooperative cancellation | 15, 16 |
| Expired leases are recovered | 13, 14 |
| Idempotency keys | 18 |
| Restart does not lose accepted jobs | 14, 17 |
| Graceful shutdown | 17 |
| Metrics and structured logs | 21, 22, 23 |
| Integration and concurrency tests pass | 1, then every task |
| Docker Compose starts the complete application | 24 |
| README explains architecture and operation | 26 |
| Benchmarks are documented | 25 |
