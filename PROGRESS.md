# Progress

Append only. Prefix each entry with `[core]` or `[web]`.

## [core] Phase 0: scaffold and project memory (2026-12-12)

**Done**
- `CLAUDE.md` (the master prompt, verbatim) and `PRODUCT.md` (Impeccable init).
- Cargo workspace with the 7 crates, each compiling as a hello-world. Workspace deps and lints: clippy pedantic as warn (errors under `-D warnings`), `unsafe_code` forbidden, `unwrap_used`/`expect_used` warn.
- `docker-compose.yml` (postgres:16 on :5432) and a `justfile` (db, dev, seed, test, lint, web, android, e2e). `just db` falls back to plain podman when no compose provider is installed.
- `.gitignore`, `.env.example`, `README.md`, `docs/DECISIONS.md`.
- The official CamDX Hackathon sandbox spec is saved at `docs/reference/camdx-sandbox-openapi.json`.
- Gates: fmt, clippy `-D warnings`, test, and `cargo check --target wasm32-unknown-unknown` for domain, shared and app all pass. `dx build --web` builds the app. `just db` brings up Postgres 16 through podman.

**Next**
- Phase 1: domain and shared contracts.

**Known issues**
- `just seed` calls `cargo run -p api -- seed`, which does nothing until Phase 3.
- This laptop has no docker compose provider; `just db` uses plain podman.
