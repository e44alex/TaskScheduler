# Forge

High-performance asynchronous job processing engine in Rust (modular monolith).

Full technical specification: [docs/SPEC.md](docs/SPEC.md).

## Layout

```text
crates/
  forge-domain/          Job, JobStatus, JobPriority, RetryPolicy. No runtime/IO deps.
  forge-application/     Use cases + ports. Depends on forge-domain.
  forge-infrastructure/  Port adapters (PostgreSQL / SQLx).
  forge-server/          Binary + composition root: config, HTTP API (Axum), tracing.
migrations/              SQLx migrations (run from repo root).
docs/SPEC.md             Technical specification.
```

## Prerequisites

- Rust stable (pinned via `rust-toolchain.toml`)
- Nightly rustfmt for formatting: `rustup toolchain install nightly --profile minimal --component rustfmt`
- Docker
- sqlx-cli: `cargo install sqlx-cli`

## Getting started

```sh
./setup.sh                      # .env, Postgres container, database, migrations
cargo run -p forge-server       # http://localhost:8080/health/live
```

## Configuration

Read from environment (`.env` loaded if present). See `.env.example`.

| Variable          | Default   | Notes                                      |
|-------------------|-----------|--------------------------------------------|
| `DATABASE_URL`    | required  | Also used by sqlx-cli                      |
| `FORGE_HTTP_HOST` | `0.0.0.0` | IP address                                 |
| `FORGE_HTTP_PORT` | `8080`    |                                            |
| `FORGE_LOG_LEVEL` | `info`    | `tracing` filter directive, e.g. `debug`   |

Invalid configuration aborts startup.

## Development

```sh
cargo +nightly fmt --all                              # rustfmt.toml uses nightly-only options
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
sqlx migrate add <name>                               # new migration in migrations/
```

CI (`.github/workflows/ci.yml`) runs the same checks on every push and PR.
