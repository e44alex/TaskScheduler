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
  forge-dashboard/       Web page to list, view, cancel and retry jobs (Leptos, runs in the browser).
migrations/              SQLx migrations (run from repo root).
docs/SPEC.md             Technical specification.
```

## Prerequisites

- Rust stable (pinned via `rust-toolchain.toml`)
- Nightly rustfmt for formatting: `rustup toolchain install nightly --profile minimal --component rustfmt`
- Docker
- sqlx-cli: `cargo install sqlx-cli`
- Trunk, only for dashboard work: `cargo install --locked trunk --version 0.22.3`

## Getting started

```sh
./setup.sh                      # .env, Postgres container, database, migrations
cargo run -p forge-server       # http://localhost:8080/health/live
```

## Configuration

Read from environment (`.env` loaded if present). See `.env.example`.

| Variable          | Default     | Notes                                     |
|-------------------|-------------|-------------------------------------------|
| `DATABASE_URL`    | required    | Also used by sqlx-cli                     |
| `FORGE_HTTP_HOST` | `127.0.0.1` | IP address; the API has no authentication |
| `FORGE_HTTP_PORT` | `8080`      |                                           |
| `FORGE_LOG_LEVEL` | `info`      | `tracing` filter directive, e.g. `debug`  |

Invalid configuration aborts startup.

## Dashboard

`forge-server` serves it at <http://localhost:8080/dashboard>. The files are part of the binary, so build the dashboard first:

```sh
(cd crates/forge-dashboard && trunk build --release)
cargo build --release -p forge-server
```

Without the first step the server still builds and runs, and `/dashboard` returns 404 with a hint.

To work on the dashboard, keep `cargo run -p forge-server` running and start a development server that reloads the page on every change:

```sh
cd crates/forge-dashboard
trunk serve                     # http://localhost:8081/dashboard
```

## Development

```sh
cargo +nightly fmt --all                              # rustfmt.toml uses nightly-only options
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
sqlx migrate add <name>                               # new migration in migrations/
```

CI (`.github/workflows/ci.yml`) runs the same checks on every push and PR, and builds the dashboard.
