# ScholarLink: platform technical reference

Use the [web app plan](WEB_APP_PLAN.md) for work order, ownership, and the Rust handoff tracker. Both laptops share this repo. The web laptop owns the student and committee browser experiences; the Rust laptop owns the server, database, simulation, and deployment.

## How to use this file

1. Use the Master prompt in [BUILD_PROMPT.md](BUILD_PROMPT.md) for product and API requirements. `CLAUDE.md` is created in Phase 0.
2. Pair on Phase 0 and Phase 1: scaffold the workspace, agree on the API contract, and share fixtures so the browser work can start before the server runs.
3. Apply the platform phase that matches the current work. W1 and W2 are Rust-owned, W3 is web-led with a joint integration gate, and W4–W6 are coordinated using the current ownership plan.

---

## 1. Collaboration protocol (both laptops follow this)

### Git workflow
- The shared integration branch always passes the current gates. Once the local demo slice is merged, keep it runnable there.
- Agree on the shared PR base when the Rust ref is published. Use short-lived branches such as `rust/<topic>` and `web/<topic>`.
- Open a PR → the other laptop reviews it within 10 minutes (skim the diff, run `just test`) → squash-merge.
- Sync with the agreed integration branch after shared-crate merges.
- **Contract change** (domain, shared DTOs, SSE events, API routes): its own tiny PR, an entry in `docs/DECISIONS.md`, tell the other laptop in the team chat, merge it first, then both rebase.
- **`Cargo.lock` conflict:** pair on the resolution and validate it with Cargo after resolving the manifests. Never hand-edit it.
- **New migration:** the Rust laptop writes migrations. Use `YYYYMMDDHHMM_name.sql`; the web laptop requests schema changes through the API handoff.
- Append `[rust]` or `[web]` entries to `PROGRESS.md`. Record handoff evidence and blockers in the [Rust tracker](WEB_APP_PLAN.md#rust-handoff-tracker).

### Fixed local setup (identical on both laptops)
- Ports: api `3000` · mock-camdx `3001` · web app `8080` · Postgres `5432`
- Start the stack with `just dev`; once it is ready, run `just seed` to reset local demo data. Both laptops use these same commands.

### Sync points
| When | What |
|---|---|
| Sat, end of morning | Contracts frozen (Phase 1 merged): agree on the student and reviewer flows, submit-during-outage behavior, and SSE recovery |
| Sat evening target | **Local demo gate:** on one replica, run Sophea end to end, show Dara’s flag, and check Sophea’s access log. Finish this before W4–W6, even if the schedule slips. |
| Sun midday | Feature freeze: only fixes, deployment of the working build, and rehearsal after this |
| Sun, 2 hours before the demo | Tag the verified build `demo-v1`. Use the local fallback if public deployment is not ready. |

---

## 2. Platform requirements

Make the first local demo reliable. Use the [ownership table](WEB_APP_PLAN.md#ownership) to route each task. The Rust laptop is responsible for the API, database, CI stack, and server operations. The web laptop builds both browser surfaces and their typed client, owns browser test specs, and delivers the release web build.

**Hard rules:**
- Edit only the paths your track owns. For a shared contract change, open a small PR and notify the other laptop before changing callers.
- Before committing code, run `cargo fmt --all`, `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo test --workspace`.
- Measure, don't claim. Every reliability or performance statement in docs or the pitch must come from a test, a load test or a screenshot you actually ran.
- Keep it hackathon-sized. Choose the simplest mechanism that holds up: Postgres features before adding Redis or Kafka; `tower` layers before custom middleware frameworks.

### Target architecture after the local demo gate

```
 Browser / Android app
        │ HTTPS (single origin in production: the api serves the web build)
 ┌──────▼─────────────── reverse proxy (Caddy) ────────────────┐
 │  TLS · compression · security headers · app traffic → API    │
 └──────┬───────────────────────────────┬──────────────────────┘
   api replica 1                   api replica 2      (stateless, identical)
   ├─ tower stack: request-id · trace · request deadlines outside SSE · limits · auth
   ├─ routes → services → domain (pure)
   ├─ worker: verification jobs (Postgres queue, FOR UPDATE SKIP LOCKED)
   ├─ outbox relay → LISTEN/NOTIFY → SSE hub (fan-out across replicas)
   └─ CamDX adapter: per-call timeout; worker: GET retry + per-service circuit breaker
        │                                         │
   Postgres 16 (single source of truth)      mock-camdx (X-Road style)
   app tables · events (append-only) · jobs · outbox · idempotency_keys
```

**Key decisions to implement and record as ADRs in `docs/adr/`:**
- **Stateless API**: session state lives in signed tokens and the DB, never in process memory, so we can run N replicas.
- **Postgres queue**: claim due verification jobs with `FOR UPDATE SKIP LOCKED` and a lease, then commit the claim before calling CamDX. An expired lease can be reclaimed; only the current claimant may publish the result. A superseded verification attempt cannot overwrite newer evidence. Check consent before each outbound attempt, including retries.
- **Postgres fan-out (W5)**: write outbox rows in the transaction that changes application state. The relay marks rows sent and calls `pg_notify` in one transaction. Send IDs or change hints, never evidence or personal data. `LISTEN/NOTIFY` wakes the live hubs; clients recover from gaps by fetching authorized snapshots per the shared SSE contract.
- **Idempotency**: follow the Phase 1 contract for consent, submit, and decision. Persist the successful response in the same transaction as the mutation. Replays must not emit another event or create another job or decision. Check for a replay before applying a version check to a repeated decision.
- **Optimistic concurrency**: enforce the decision’s `expected_version` in the database write. A stale decision returns `409 Conflict`; the client reloads the latest state and retains the reviewer’s unsent reason.
- **Resilient CamDX calls**: use a per-call timeout (e.g. 3 s). The worker retries transient GET failures with capped, jittered backoff; each retry is scheduled as another durable attempt. In W5, add a breaker per ministry service per replica (open after five consecutive transient failures, allow one probe after 30 s). An open circuit reschedules work; it does not change `Unavailable` to `NotFound` or reject the application.
- **Append-only audit**: protect `application_events` and `data_access_log` with DB triggers that reject UPDATE and DELETE. Run the API with a non-owner role that cannot truncate the tables or disable the triggers. Audit each outbound CamDX attempt and each committee detail read.

### Phases

Run one at a time. Each ends with green gates, a PR to `main`, and a `PROGRESS.md` entry. W1–W3 deliver the local demo. If time runs short, keep that demo and its test coverage intact; use the local fallback and omit unverified scale, deployment, or chaos claims.

#### W1: platform baseline
- Extend Phase 0’s Compose setup to run Postgres 16, mock-camdx, and one API, with a simple baseline build for the Rust services. Add health checks as each service becomes runnable. Keep the fixed ports and verify `just dev` and `just seed` once the adapter and migrations land.
- A typed config struct loaded from env, validated at startup (fail fast with a clear message). `.env.example` updated.
- Structured JSON logs via `tracing` with a request ID propagated in `x-request-id`. Log route templates and internal IDs; exclude query strings, credentials, and payloads.
- `/healthz` checks process liveness. `/readyz` checks that the API is initialized and can use Postgres. Ministry failures are reported separately and do not remove API replicas from routing. Graceful shutdown drains in-flight requests and closes SSE so clients can reconnect.
- GitHub Actions CI: fmt, clippy `-D warnings`, test (with a Postgres service container), `wasm32` build of the app, `cargo deny check` (or `cargo audit`). Cache with `Swatinem/rust-cache`.

#### W2: local API and verification (replaces BUILD_PROMPT Phase 3)
- Implement the demo routes in `CLAUDE.md` section 6 with sqlx on Postgres, authentication, role and resource checks, consent enforcement, and `data_access_log` writes. Implement W4 session and W5 operational routes in those phases.
- Run the durable verification worker and a single-replica SSE hub. Publish each record as it resolves, persist application state before notifying, and let clients resync from authorized snapshots. Implement idempotency, optimistic concurrency, and append-only triggers.
- A typed error model `{code, message_key, details}` mapped from domain errors. Request validation at the edge.
- Integration tests against real Postgres and in-process mock-camdx: Sophea approved; Dara flagged; Vichea can submit while IDPoor times out and advances after recovery; concurrent same-key submits create one application transition and replay the response; changed input with the same key returns 409; a concurrent decision returns 409; a repeat of the winning decision replays; an expired job lease is reclaimed; and the DB rejects UPDATE and DELETE on both audit tables.

#### W3: committee web app and full local demo (replaces BUILD_PROMPT Phase 6)
- Use `/impeccable shape` for the committee surface, then build the queue split view, evidence panel, checklist, timeline, DecisionBar with a required reason, j/k and Enter navigation, and live updates. Use the shared tokens and base components; add the dense components and committee styles in your own paths.
- Build the typed API client in `crates/app/src/api_client/` early and reuse it on both browser surfaces. Retry reads and only those writes covered by the idempotency contract. Generate one key per user action and reuse it across retries.
- Design the 409 conflict, offline, and SSE reconnect states. Test that a decision made while the student is disconnected appears after reconnecting. Check screenshots at 1440 and 1024, run `/impeccable critique` and `/impeccable audit`, and fix high-severity issues.
- The web laptop owns the Playwright cases for Sophea and Dara. Before W4, run them against the local stack and rehearse with the Rust laptop: Sophea signs in, consents, sees records arrive, submits, gets a reasoned decision live, and opens the access log. Show Dara’s IDPoor mismatch as a flag for human review.

#### W4: web security
- For public deployment, web sessions use `HttpOnly; Secure; SameSite=Lax` cookies with short expiry and refresh. Mobile uses bearer tokens. Enforce the Phase 1 CSRF and session contract, including on refresh and logout.
- Security headers through Caddy or `tower-http`: CSP (tight; allow wasm with `'wasm-unsafe-eval'`), HSTS, `X-Content-Type-Options`, `Referrer-Policy`, `Permissions-Policy`. A CORS allowlist for dev only; production is same-origin.
- Rate-limit auth routes before making the demo reachable from the internet.
- PII at rest: store `personal_id` as an HMAC (for lookups) plus an AES-GCM encrypted value, with separate keys from env. Test role and resource authorization, including cross-student access, reviewer program scope, and SSE scope.
- Write `docs/SECURITY.md`: the assets, actors, top five threats, and mitigations. Gate public deployment on synthetic data, restricted access to the simulation, and non-default reviewer credentials supplied at deployment.
- Both laptops rerun the local demo after the session changes.

#### W5: scale-out, observability, and web delivery
- Run **two API replicas behind Caddy** in Compose. Add the transactional outbox and test that a client on replica 2 sees an event from replica 1. Also test that a state change missed during a database listener disconnect is visible after resync.
- Add per-ministry circuit breakers and verify that an IDPoor outage does not fail `/readyz`. Add internal Prometheus `/metrics` for request rate, latency, upstream outcomes, breaker state, queue depth, and SSE connections. The chair-only **System status** page reports ministry health, p95 latency, and queue depth via `/api/v1/ops/status`.
- Index the keyset-paginated queue for its supported sort orders and index flag lookups. `just seed-large` runs the generator in `load/` against a local load-test database and keeps the five demo personas intact. Capture `EXPLAIN ANALYZE` on 50k synthetic applications.
- Add write rate limits (`tower_governor`), concurrency limits, and load shedding that returns `503` with `Retry-After`. Run the deadline-day spike test in `load/` (k6 or `oha`): simultaneous student submissions and reviewer paging. Record p50/p95/p99, requests per second, and error rate in `docs/ARCHITECTURE.md`. Fix one measured bottleneck and rerun with the same workload.
- Serve the release web build at `/`: use `opt-level = "z"`, `lto = true`, `wasm-opt`, long-cache hashed assets, and revalidation for `index.html`. Add a PWA manifest, icons, and a service worker that caches only the public app shell and assets. Offline, show that live status is unavailable; do not cache authenticated responses, evidence, or access logs.
- Aim for LCP under 2.5 s on simulated slow 4G. Record the test conditions, measured LCP, and compressed WASM size. OpenAPI (`utoipa`, `/api/docs`) is stretch work after the demo is ready.

#### W6: deploy and rehearse
- Multi-stage `Dockerfile` using `cargo-chef` for cached builds and a small runtime image (distroless or debian-slim), running as non-root.
- Deploy a **demo URL** (Fly.io, Render, or a small VPS with Compose and Caddy) from `demo-v1` after the W4 deployment gate passes. Document it in `deploy/README.md` and keep the local `just dev` fallback.
- Supply the pitch lead with the **chaos rehearsal** for `docs/DEMO.md`: on one local replica with the W5 breaker enabled, make only IDPoor fail; open the breaker using a scripted sequence of transient failures; submit an application and show it remains in *Verifying*; restore IDPoor and show the retry and live update. If a short demo-only breaker cooldown is needed, document that setting and the measured rehearsal duration.
- Playwright e2e (golden path plus Dara flagged) running in CI against the compose stack.
- Finish `docs/ARCHITECTURE.md`: the diagram, ADR index, measured numbers, and the path from simulated adapters to a real pilot (CamDX registration and service authorization, CamDigiKey onboarding, integration validation, backups, and retention policy).

### Definition of done for this track
- **Minimum demo:** W1–W3 pass on one replica. Sophea gets a live decision with a reason, Dara’s flag stays visible for human review, and the student can see their access log. The committee app passes Impeccable critique and audit with no open high-severity issues. Keep this version runnable if later phases slip.
- **Full web track:** W4–W6 pass as well:
  - `docker compose up` brings up 2 replicas + Postgres + mock-camdx + Caddy, and the full demo works through it.
  - CI is green on `main`, including e2e, and the tagged demo is reachable by judges.
  - `docs/ARCHITECTURE.md` contains **measured** load-test and web-performance numbers.
  - The chaos demo works three times in a row.

---

## 3. Lines this track gives the pitch (use only after verification)

- "Stateless API, horizontally scaled: we ran 2 replicas with live updates shared through Postgres."
- "Deadline-day load test: **[N]** requests per second at p95 **[X] ms** on one laptop."
- "If a ministry service goes down, students can still apply. Records verify automatically when it recovers. Watch." *(chaos demo)*
- "Students can see CamDX lookup attempts and committee detail views in a database-protected, append-only access log."
- "We demonstrated the CamDX adapter with simulated data. A real pilot needs CamDX registration, service authorization, and integration validation."
