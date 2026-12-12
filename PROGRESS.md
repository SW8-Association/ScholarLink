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

## [core] Phase 1: domain and contracts (2026-12-12)

**Done**
- `crates/domain`: typed ids; records and `Lookup<T>` (pending / verified / not found / unavailable); consent with `permits()`; programme and declaration; the single `transition()` state machine with typed errors and events; `evaluate()` with explainable checks, flags and a priority band; `MsgKey` with Khmer and English checked at compile time, plus date and time formatting (`12 ធ្នូ 2026`, ICT); demo fixtures for the 5 personas (feature `fixtures`).
- `crates/shared`: DTOs for every route in section 6 (plus 4 additive routes), the `ServerEvent` SSE enum, `ApiError` with HTTP mapping, and route constants.
- `docs/API.md`, with JSON examples generated from the real types (`cargo run -p shared --example api_examples`).
- Tests: 35 domain and 12 shared. Every (status × command × role) combination is checked against a hand-written table (31 legal combinations). A proptest runs random command sequences and checks the invariants. Every rule branch is covered, with one test per seeded persona. DTO JSON round-trips and pinned wire shapes.
- Gates: fmt, clippy pedantic `-D warnings`, tests, and wasm32 builds of domain, shared and app all pass.

**Contracts are now frozen.** See DECISIONS.md for what changed from the illustrative model.

**Next**
- Laptop 1: Phase 2 (mock-camdx with personas.json, the camdx and identity crates, the CamDX sandbox adapter).
- Laptop 2: W1/W2 (API) from `docs/TEAMMATE_WEB_PROMPT.md`.
