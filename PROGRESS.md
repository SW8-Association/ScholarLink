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

## [core] Phase 2: simulated CamDX and CamDigiKey (2026-12-12)

**Done**
- `seed/personas.json`: the programme, 5 personas (records, declarations, Vichea's failure rule, the sandbox mapping), and 2 committee users. A test checks that it matches `domain::fixtures`.
- `crates/mock-camdx` (port 3001): X-Road-style services `/r1/CAMDX-DEV/GOV/{MOP/IDPOOR/household-status, MOEYS/EXAM/bacii-result, MOEYS/HEI/enrollment}` that require `X-Road-Client` (401) and `X-ScholarLink-Consent` (403), return `X-Road-Id`/`X-Road-Request-Id`/`X-Road-Service`, add 300–1200 ms latency, and inject failures (persona rules, `?fail=`, admin on/off switches). A simulated CamDigiKey: the authorize page (Khmer/English persona picker, clearly labelled a simulation), approve/deny, and a token endpoint with a signed id_token and single-use codes. Admin reset for reruns.
- `crates/camdx`: the `DataExchange` port, `XRoadRestClient` (status → `Lookup` mapping), and `SandboxClient` for the official CamDX sandbox (the live test passes with the token).
- `crates/identity`: the `IdentityProvider` port, `CamDigiKeyClient`, and id_token signing and verification.
- Tests: 22 in mock-camdx (each persona end to end through the real client with the expected evaluation, Vichea timing out twice then recovering, outage and recovery, every X-Road header rule, query-flag failures, the whole sign-in flow, single-use codes, nonce and signature checks, rejected redirects, HTML escaping), 10 in camdx (+1 live, ignored), 4 in identity, 36 in domain.
- The authorize page was checked at 390 px and 1440 px in both languages. The persona rows were reworked on mobile so the action sits next to the name.

**Next**
- Laptop 1: Phase 4 (student flow in the app), after W1/W2 land.
- The api (Phase 3) wires `XRoadRestClient` / `SandboxClient` and `CamDigiKeyClient` by `CAMDX_MODE` / `IDENTITY_MODE`, and reuses `mock_camdx::seed` for `just seed`.

**Known issues**
- Impeccable `shot` needs Chromium, which isn't installed on this laptop. Screenshots were taken with headless Firefox instead.
- Only Sophea maps to a sandbox person; in `CAMDX_MODE=sandbox` the other personas come back as not found.
