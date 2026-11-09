#!/usr/bin/env bash
# Local dev bootstrap: .env, Postgres container, database, migrations.
set -euo pipefail
cd "$(dirname "$0")"

require() {
  command -v "$1" >/dev/null 2>&1 || { echo "error: '$1' not found. Install: $2" >&2; exit 1; }
}

require docker "https://docs.docker.com/get-docker/"
require sqlx "cargo install sqlx-cli"

if [[ ! -f .env ]]; then
  cp .env.example .env
  echo "created .env from .env.example"
fi

docker compose up -d --wait --remove-orphans
sqlx database create
sqlx migrate run
