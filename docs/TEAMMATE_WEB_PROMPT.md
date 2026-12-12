# ScholarLink: Web Platform track prompt (Laptop 2)

For the teammate building the **web architecture**: a reliable, scalable API, the committee web app, web delivery, deployment and observability. It runs in parallel with Laptop 1 (Core and Mobile track, `docs/BUILD_PROMPT.md`) **in the same repo**.

## How to use this file

1. `git clone` the repo and open Claude Code at the repo root. The Impeccable skill and its hooks come with the repo in `.claude/`.
2. **Saturday morning, sit with Laptop 1** for Phase 0 (scaffold) and Phase 1 (domain and contracts) from `BUILD_PROMPT.md`. Don't split before the contracts are frozen; that's how two laptops end up building two different apps.
3. Then paste the **Track prompt** (section 2) once, and run phases **W1 → W6** one at a time.
4. Follow the **collaboration protocol** (section 1) all weekend.

---

## 1. Collaboration protocol (both laptops follow this)

### Ownership map
Only the owner edits these paths freely. Anyone else opens a small PR and asks first.

| Path | Owner |
|---|---|
| `crates/domain/`, `crates/shared/`, `Cargo.toml` (workspace deps), `CLAUDE.md`, `app/assets/tokens.css` | **Shared**: change only by agreement, in a small PR of its own, merged first |
| `crates/mock-camdx/`, `crates/camdx/`, `crates/identity/`, `seed/` | Laptop 1 (Core and Mobile) |
| `app/src/student/`, `app/src/components/` (base components), mobile config, `app/assets/main.css` | Laptop 1 |
| `crates/api/`, `migrations/` | **Laptop 2 (Web Platform)** |
| `app/src/committee/`, `app/src/components/committee/` (Table, SplitView, DecisionBar, Filters), `app/src/api_client/`, PWA files | **Laptop 2** |
| `deploy/`, `docker-compose.yml`, `Dockerfile`, `.github/workflows/`, `e2e/`, `load/`, `docs/ARCHITECTURE.md`, `docs/adr/` | **Laptop 2** |
| `docs/DECISIONS.md`, `PROGRESS.md` | Both. Append only, and prefix each entry with `[core]` or `[web]` |

### Git workflow
- `main` always runs the demo. Nobody pushes broken code to `main`.
- Short-lived branches: `core/<topic>` on Laptop 1 and `web/<topic>` on Laptop 2. One branch per phase or smaller.
- Open a PR → the other laptop reviews it within 10 minutes (skim the diff, run `just test`) → squash-merge.
- **Every hour**, and right after any shared-crate merge: `git pull --rebase origin main`.
- **Contract change** (domain, shared DTOs, SSE events, API routes): its own tiny PR, an entry in `docs/DECISIONS.md`, tell the other laptop in the team chat, merge it first, then both rebase.
- **`Cargo.lock` conflict:** take either side, run `cargo build`, and commit the result. Never hand-edit it.
- **New migration:** only Laptop 2 writes migrations. Name them with timestamps (`YYYYMMDDHHMM_name.sql`) so they never collide. Laptop 1 asks for schema changes.

### Fixed local setup (identical on both laptops)
- Ports: api `3000` · mock-camdx `3001` · web app `8080` · Postgres `5432`
- `just dev` starts everything. `just seed` resets the demo data. Both laptops must be able to run `main` with those two commands.

### Sync points
| When | What |
|---|---|
| Sat, end of morning | Contracts frozen (Phase 1 merged) |
| Sat evening | **Integration check:** Laptop 1's student app runs against Laptop 2's API for Sophea's full flow |
| Sun midday | Feature freeze: only fixes and polish after this |
| Sun, 2 hours before the demo | Code freeze. Tag `demo-v1` and deploy it |

---

## 2. Track prompt

> Paste everything between the lines into Claude Code on Laptop 2.

---

You are the **web platform architect** for ScholarLink. First read `CLAUDE.md` (the product, stack, domain model, API, design direction and quality gates) and `docs/TEAMMATE_WEB_PROMPT.md` section 1 (ownership and git workflow). Everything there still applies; this prompt adds your track.

**Your mission:** make ScholarLink's web side **reliable, scalable and high-quality**, and make that visible in the demo. Concretely, you own:
1. the **API server** (`crates/api`) and the database (`migrations/`);
2. the **committee web app** (`app/src/committee/`) and the typed API client;
3. **web delivery, deployment, CI, observability and load testing**.

**Hard rules:**
- Edit only the paths your track owns (see the ownership map). For a shared contract change, open a separate small PR and stop to tell me, so I can coordinate with Laptop 1.
- Work on `web/<topic>` branches. Before every commit run `cargo fmt --all`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace`. Append to `PROGRESS.md` with the `[web]` prefix.
- Measure, don't claim. Every reliability or performance statement in docs or the pitch must come from a test, a load test or a screenshot you actually ran.
- Keep it hackathon-sized. Choose the simplest mechanism that holds up: Postgres features before adding Redis or Kafka; `tower` layers before custom middleware frameworks.

### Target architecture

```
 Browser / Android app
        │ HTTPS (single origin in production: the api serves the web build)
 ┌──────▼─────────────── reverse proxy (Caddy) ────────────────┐
 │  TLS · compression · security headers · /api → api replicas  │
 └──────┬───────────────────────────────┬──────────────────────┘
   api replica 1                   api replica 2      (stateless, identical)
   ├─ tower stack: request-id → trace → timeout → rate-limit → load-shed → auth
   ├─ routes → services → domain (pure)
   ├─ worker: verification jobs (Postgres queue, FOR UPDATE SKIP LOCKED)
   ├─ outbox relay → LISTEN/NOTIFY → SSE hub (fan-out across replicas)
   └─ CamDX client per service: timeout + retry (idempotent GETs only) + circuit breaker
        │                                         │
   Postgres 16 (single source of truth)      mock-camdx (X-Road style)
   app tables · events (append-only) · jobs · outbox · idempotency_keys
```

**Key decisions to implement and record as ADRs in `docs/adr/`:**
- **Stateless API**: session state lives in signed tokens and the DB, never in process memory, so we can run N replicas.
- **Postgres as the queue and the bus**: a `jobs` table with `SKIP LOCKED` for verification work, plus a transactional **outbox** relayed through `LISTEN/NOTIFY` so every replica's SSE hub gets every event. No Redis.
- **Idempotency**: `Idempotency-Key` header required on `submit`, `decision` and `consent`; stored responses replayed for 24 hours. Double-taps on slow 3G must never create duplicates.
- **Optimistic concurrency**: a `version` column on applications. Two reviewers deciding at the same moment → the second gets `409 Conflict` with a clear message, never a silent overwrite.
- **Resilient CamDX calls**: per-service timeout (e.g. 3 s), at most 2 retries with jittered backoff on GETs, a **circuit breaker per ministry service** (closed → open after 5 consecutive failures → half-open probe after 30 s). An open circuit means the record shows `Unavailable` and the job is rescheduled, never failed.
- **Append-only audit**: `application_events` and `data_access_log` are protected by a DB trigger that rejects UPDATE and DELETE.

### Phases

Run one at a time. Each ends with green gates, a PR to `main`, and a `PROGRESS.md` entry.

**W1: platform baseline**
- `docker-compose.yml`: postgres:16, mock-camdx, api (and later the caddy proxy and a second api replica). Health checks on each.
- A typed config struct loaded from env, validated at startup (fail fast with a clear message). `.env.example` updated.
- Structured JSON logs via `tracing` with a request id propagated in `x-request-id`; never log PII (log ids only).
- `/healthz` (liveness) and `/readyz` (DB and mock-camdx reachability). Graceful shutdown that drains in-flight requests and SSE.
- GitHub Actions CI: fmt, clippy `-D warnings`, test (with a Postgres service container), `wasm32` build of the app, `cargo deny check` (or `cargo audit`). Cache with `Swatinem/rust-cache`.

**W2: reliable API (replaces BUILD_PROMPT Phase 3)**
- Every route in `CLAUDE.md` section 6, with sqlx on Postgres, the auth and roles middleware, consent enforcement before any CamDX call, and `data_access_log` writes.
- Implement the ADR mechanisms above: jobs queue and worker, outbox → `LISTEN/NOTIFY` → SSE hub, idempotency keys, optimistic concurrency, CamDX timeout/retry/circuit breaker, append-only triggers.
- A typed error model `{code, message_key, details}` mapped from domain errors. Request validation at the edge.
- OpenAPI via `utoipa`, with Swagger UI at `/api/docs`.
- Integration tests against real Postgres and in-process mock-camdx: Sophea approved, Dara flagged, Vichea recovers after a timeout, double submit with the same key gives one application, a concurrent decision gives a 409, and UPDATE on events is rejected.

**W3: scale-out and data**
- Queue queries: keyset (cursor) pagination; indexes on `(program_id, status, priority, submitted_at)` and on flag lookups. Run `EXPLAIN ANALYZE` on the queue query with 50k seeded applications and paste the plan into `docs/ARCHITECTURE.md`.
- `just seed-large`: generate 50k realistic synthetic applications (across provinces, grades and flags) for load testing. Keep the 5 demo personas on top.
- Run **2 api replicas behind Caddy** in compose. Prove that an SSE event raised on replica 1 reaches a client connected to replica 2 (with an automated test or script).
- Rate limiting (`tower_governor`) on auth and write routes; `ConcurrencyLimit` and load shedding with a 503 and `Retry-After` under overload.
- A load test in `load/` (k6 or `oha`) for the **deadline-day spike** scenario: many students submitting while reviewers page through the queue. Record p50/p95/p99 and the error rate on one laptop in `docs/ARCHITECTURE.md`. Find the bottleneck, fix one thing, and re-measure.

**W4: web security**
- Web sessions use `HttpOnly; Secure; SameSite=Lax` cookies with short expiry plus refresh. Mobile uses bearer tokens. CSRF protection on cookie-authenticated writes.
- Security headers through Caddy or `tower-http`: CSP (tight; allow wasm with `'wasm-unsafe-eval'`), HSTS, `X-Content-Type-Options`, `Referrer-Policy`, `Permissions-Policy`. A CORS allowlist for dev only; production is same-origin.
- PII at rest: store `personal_id` as an HMAC (for lookups) plus an AES-GCM encrypted value, with keys from env. Roles enforced on every route by a test that walks the router.
- `docs/SECURITY.md`: the threat model in one page (assets, actors, top 5 threats, mitigations).
- **Integration check with Laptop 1** at the end of this phase.

**W5: committee web app and web delivery (replaces BUILD_PROMPT Phase 6)**
- Build the committee surface exactly as `CLAUDE.md` describes (queue split view, evidence panel, checklist, timeline, DecisionBar with a required reason, j/k keyboard navigation, live updates). Use `/impeccable shape` for the committee surface first, then build with the shared tokens and base components. Add only the dense components you own.
- Make the 409 conflict, offline and SSE-reconnect states designed states, not raw errors.
- Typed API client in `app/src/api_client/`, shared by student and committee, with retries for idempotent calls and automatic `Idempotency-Key` on writes.
- Web delivery: release build with `opt-level = "z"`, `lto = true`, `wasm-opt`; hashed static assets with long-cache headers and a no-cache `index.html`; the api serves the build at `/`. A PWA manifest and icons, plus a service worker caching the app shell so a student on bad signal still sees their status page.
- Performance budget, measured with Lighthouse (or Playwright tracing) on simulated slow 4G: LCP < 2.5 s and the compressed wasm size recorded. Record the numbers.
- Screenshots at 1440 and 1024 → `/impeccable critique` → fix → `/impeccable audit` → fix.

**W6: deploy, observability and the chaos demo**
- Multi-stage `Dockerfile` using `cargo-chef` for cached builds and a small runtime image (distroless or debian-slim), running as non-root.
- Deploy a **public demo URL** (Fly.io, Render, or a small VPS with compose and Caddy) from the `demo-v1` tag. Document the steps in `deploy/README.md`. Keep a local `just dev` fallback in case the venue Wi-Fi fails.
- A Prometheus `/metrics` endpoint: request rate, latency histogram, CamDX call outcomes per service, circuit-breaker state, job queue depth, SSE connections.
- An **admin "System status" page** in the committee app: each ministry service (IDPoor, BacII, enrollment) shows healthy / degraded / circuit open, with p95 latency and the queue depth.
- **Chaos demo script** (`docs/DEMO.md`, the reliability section): stop the IDPoor mock → the circuit opens and the status page turns amber → students can still apply (records show "retrying") → restart the mock → the jobs drain and records verify automatically. Rehearse it; it's a 30-second proof that the system is production-minded.
- Playwright e2e (golden path plus Dara flagged) running in CI against the compose stack.
- Finish `docs/ARCHITECTURE.md`: the diagram, ADR index, measured numbers, how the mock CamDX/CamDigiKey adapters get swapped for real ones, and the production path (managed Postgres, horizontal replicas, CamDX member registration, backups, retention policy).

### Definition of done for this track
- `docker compose up` brings up 2 replicas + Postgres + mock-camdx + Caddy, and the full demo works through it.
- CI is green on `main`, including e2e.
- `docs/ARCHITECTURE.md` contains **measured** load-test and Lighthouse numbers, not estimates.
- The chaos demo works three times in a row.
- The committee app passes an Impeccable critique and audit with no open high-severity issues.

---

## 3. Lines this track gives the pitch (fill in your measured numbers)

- "Stateless API, horizontally scaled: we ran 2 replicas with live updates shared through Postgres."
- "Deadline-day load test: **[N]** requests per second at p95 **[X] ms** on one laptop."
- "If a ministry service goes down, students can still apply. Records verify automatically when it recovers. Watch." *(chaos demo)*
- "Every data access is logged in an append-only log that the database itself protects."
- "Moving to real CamDX is one adapter. Everything else is already production-shaped."
