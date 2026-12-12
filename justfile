# ScholarLink task runner. Fixed ports: api 3000 · mock-camdx 3001 · web 8080 · Postgres 5432.
set dotenv-load := true
set shell := ["bash", "-euo", "pipefail", "-c"]

default:
    @just --list

# Start Postgres (docker compose, podman compose, or plain podman) and wait until it is ready.
db:
    #!/usr/bin/env bash
    set -euo pipefail
    if command -v docker >/dev/null && docker compose version >/dev/null 2>&1; then
        docker compose up -d --wait postgres
    elif command -v podman-compose >/dev/null; then
        podman-compose up -d postgres
    elif command -v podman >/dev/null; then
        podman volume exists scholarlink-pg || podman volume create scholarlink-pg >/dev/null
        if ! podman container exists scholarlink-postgres; then
            podman run -d --name scholarlink-postgres \
                -e POSTGRES_USER=scholarlink -e POSTGRES_PASSWORD=scholarlink -e POSTGRES_DB=scholarlink \
                -p 5432:5432 -v scholarlink-pg:/var/lib/postgresql/data \
                docker.io/library/postgres:16 >/dev/null
        else
            podman start scholarlink-postgres >/dev/null
        fi
    else
        echo "Need docker or podman. Or set DATABASE_URL to a hosted Postgres." >&2; exit 1
    fi
    # The port opens before Postgres accepts connections, so ask Postgres itself when we can.
    ready() {
        if command -v podman >/dev/null && podman container exists scholarlink-postgres 2>/dev/null; then
            podman exec scholarlink-postgres pg_isready -q -U scholarlink -d scholarlink
        else
            (exec 3<>/dev/tcp/127.0.0.1/5432) 2>/dev/null
        fi
    }
    for _ in $(seq 1 60); do
        if ready; then echo "Postgres is up on :5432"; exit 0; fi
        sleep 1
    done
    echo "Postgres did not come up on :5432" >&2; exit 1

# Stop Postgres (data is kept in the scholarlink-pg volume).
db-stop:
    -docker compose stop postgres 2>/dev/null || podman stop scholarlink-postgres

# Reset the demo data: run migrations and load seed/personas.json (needs the api, Phase 3).
seed: db
    cargo run -p api -- seed

# Run everything locally: Postgres, mock-camdx (:3001), api (:3000) and the web app (:8080).
dev: db
    #!/usr/bin/env bash
    set -euo pipefail
    trap 'kill 0' EXIT INT TERM
    cargo run -p mock-camdx &
    cargo run -p api &
    (cd crates/app && dx serve --web --port 8080) &
    wait

# Web app only, on :8080.
web:
    cd crates/app && dx serve --web --port 8080

# Android build on an emulator or USB device (needs the Android SDK and NDK).
android:
    cd crates/app && dx serve --android --no-default-features --features mobile

# Format, then clippy with warnings as errors.
lint:
    cargo fmt --all
    cargo clippy --workspace --all-targets -- -D warnings

# All quality gates: fmt check, clippy, tests and the wasm32 build of the shared crates.
test:
    cargo fmt --all -- --check
    cargo clippy --workspace --all-targets -- -D warnings
    cargo test --workspace
    cargo check -p domain -p shared -p app --target wasm32-unknown-unknown

# Playwright golden-path test (web). Expects `just dev` to be running.
e2e:
    cd e2e && npx playwright test
