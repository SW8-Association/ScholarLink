# ScholarLink build prompt (Rust · Web + Android/iOS · Impeccable design)

A ready-to-paste prompt pack for building ScholarLink with Claude Code in this repo. The Impeccable design skill and its hooks are already installed in `.claude/`.

## How to use this file (read first: it saves hours)

1. Open Claude Code at the repo root.
2. Paste the **Master prompt** (section A) **once**. In Phase 0 it gets saved as `CLAUDE.md`, so every later session and teammate inherits it.
3. Run the **Phase prompts** (section B) **in order, one at a time**. Each phase ends green (fmt, clippy, tests) with a commit. Don't paste everything at once: small phases give better code and are easier to recover when something breaks.
4. Follow the [web app plan and Rust handoff tracker](WEB_APP_PLAN.md) for the confirmed team split. Pair on the Phase 0 scaffold and Phase 1 contracts. The web laptop owns both browser flows and can build against agreed fixtures while the Rust laptop implements the API.

**Two-laptop split:**

| When | Rust laptop | Web laptop |
|---|---|---|
| Sat morning | **Together:** Phase 0 scaffold · Phase 1 domain and API contracts | **Together:** lock the agreed API seam and prepare fixtures |
| Sat midday | Phase 2 adapters · API platform baseline and auth | Shared UI · student flow against fixtures |
| Sat afternoon | Local API, verification worker, reviewer routes, and SSE | Committee flow · browser API wiring · Playwright |
| Sat evening target | **Together:** verify Sophea’s end-to-end path, Dara’s flag, and the access log on one replica | **Together:** gate the demo on real API and browser evidence |
| Sun morning | Server hardening and optional native or scale-out work | Browser accessibility, responsive fixes, and demo rehearsal |
| Sun midday | Feature freeze; deploy the verified build if ready | Deliver the verified browser build and rehearse the local fallback |
| Sun, the last 2 hours | **Freeze code.** Rehearse the demo and record a backup video | Same |

Other teammates: one owns the pitch and the demo script all weekend; others join a track as reviewers and testers.

---

## A. Master prompt

> Copy everything between the lines.

---

You are the lead engineer and design director for **ScholarLink**, a hackathon project for **CamDX Hackathon 2026** (Cambodia) by Team Icon Sticc, SETEC Institute. We have **two days** and the demo is the deliverable. Work in small, verified vertical slices. Prefer working software over breadth. Make sensible default decisions without asking unless something is truly blocking.

### 1. Product

**One line:** Students apply for a scholarship once with **CamDigiKey**. ScholarLink fetches the records the government already holds through **CamDX**, so committees decide on verified data instead of photocopies.

**The problem.** Today a student from a low-income family hands in an application form, a 4×6 photo, receipt copies, an extra "poor priority" form and letters confirmed by the commune office. Committees still can't verify financial need, and better-off students take places meant for students from low-income families.

**Users and their jobs:**
- **Student** (mobile-first, Android majority, often on slow 3G/4G, Khmer-first): sign in, understand what will be shared, consent, apply in under 5 minutes, follow the status, get the decision.
- **Committee reviewer** (desktop web, works through a queue of hundreds): see each application with verified records side by side, spot problems fast, decide with a written reason.
- **Assisted-application officer** (school, university or commune staff; stretch): applies on behalf of a student who is present, with the student's consent and the officer's identity logged.

**Records fetched through CamDX (MVP = these 3):**
1. **IDPoor status**: Ministry of Planning. Household found / not found / expired; Level 1 (very poor) or Level 2 (poor); valid-until date.
2. **BacII (Grade 12) exam result**: MoEYS. Exam year, candidate number, overall grade A–F, subject grades.
3. **University enrollment**: the institution, or MoEYS higher-education data. Institution, programme, year of study, status (active / deferred / withdrawn).

**Principles that shape every decision:**
- **People decide.** The system shows an explainable checklist, never an opaque auto-rejection. "Not found in IDPoor" is a flag for a reviewer, not a rejection.
- **Never blame the student for infrastructure.** If a ministry service is down, the application waits in *Verifying* and retries.
- **Privacy by design.** Consent for each record and purpose, minimum data, append-only audit log, and a "Who viewed my data" page for the student.
- **Dignity.** Copy says "students from low-income families", not "poor students". Poverty status shows as a neutral verified fact.

### 2. Scope

**MVP (must work in the demo):** CamDigiKey sign-in (simulated) → scholarship list → consent → records fetched live through simulated CamDX → submit → committee queue → detail with evidence → decision with reason → the student sees the status update live → the student's "Who viewed my data" log. Khmer and English UI.

**Stretch (only after the MVP is polished):** Telegram bot notification · assisted applications · duplicate-application detection · reviewer "request more info" loop · appeal · CSV export of decisions · OpenAPI docs page.

**Out of scope:** real CamDX or CamDigiKey connectivity (it sits behind an adapter interface), payments, document OCR, a native iOS build if no Mac is available.

### 3. Tech stack (decided; don't re-litigate)

| Concern | Choice | Why |
|---|---|---|
| Language | Rust (stable, edition 2021+) for everything | One language, shared types, memory safety for citizen data |
| UI (web + Android + iOS) | **Dioxus** (latest stable, 0.7+), one RSX codebase, `dioxus-router` | One codebase targets web (WASM) and mobile (Android/iOS webview) |
| Styling | Plain CSS with design tokens in CSS custom properties (`crates/app/assets/tokens.css`, `crates/app/assets/main.css`). **No Tailwind, no component kit.** | Full control over craft; Impeccable can audit it |
| API server | **Axum** + Tokio + `tower-http` (CORS, trace, compression) | Mature, fast, simple |
| Realtime | Server-Sent Events from Axum | Simpler than WebSockets; enough for status pushes |
| DB | **Postgres 16** via `docker compose` (dev and deploy), `sqlx` with runtime queries (`query_as::<_, T>`, no compile-time macros), migrations in `migrations/`. If Docker won't run on a laptop, point `DATABASE_URL` at a free hosted Postgres. | One database from laptop to production; `LISTEN/NOTIFY` and `SKIP LOCKED` give us realtime fan-out and a job queue without Redis |
| HTTP client | `reqwest` (rustls) | Works natively and in WASM |
| Auth tokens | `jsonwebtoken` (sessions and the simulated CamDigiKey id_token); `argon2` for committee passwords | |
| IDs and time | `uuid` v7, `time` (or `chrono`, pick one) | |
| Errors and logs | `thiserror` in libraries, `anyhow` only in binaries, `tracing` | |
| Tests | `cargo test`, `proptest` for the state machine and rules, Playwright e2e for the golden path on web | |

**Fallback, only if Dioxus mobile blocks us for more than 45 minutes:** keep every crate and switch the UI crate to **Leptos (CSR) wrapped in Tauri 2** for Android/iOS. Write the decision down in `docs/DECISIONS.md`.

### 4. Architecture

Hexagonal: the pure domain sits in the middle, and every external system sits behind a trait. Mock and real adapters are chosen by configuration.

```
            ┌───────────────────── app (Dioxus) ─────────────────────┐
            │  Student UI (mobile-first)   Committee UI (desktop)    │
            │  uses: shared DTOs + i18n + api-client                 │
            └───────────────┬────────────────────────────────────────┘
                            │ HTTPS JSON + SSE
            ┌───────────────▼──────────────── api (Axum) ─────────────┐
            │ routes → services (use cases) → domain (pure rules)     │
            │ ports: IdentityProvider · DataExchange · Notifier ·     │
            │        Repo · Clock                                     │
            └──────┬──────────────────┬──────────────────┬────────────┘
     CamDigiKey    │   CamDX (X-Road) │ REST             │ Postgres
   (OIDC-like)     │                  │                  │
┌──────────────────▼──┐  ┌────────────▼──────────────────────────────┐
│ mock-camdx: /oauth  │  │ mock-camdx: /r1/... security-server style │
│ authorize + token   │  │  ├─ GOV/MOP/IDPOOR   household-status     │
│ persona picker page │  │  ├─ GOV/MOEYS/EXAM   bacii-result         │
└─────────────────────┘  │  └─ GOV/MOEYS/HEI    enrollment           │
                         └───────────────────────────────────────────┘
```

**Workspace layout:**
```
Cargo.toml                 # [workspace], shared deps and lints
crates/
  domain/       # PURE: types, application state machine, eligibility rules, i18n keys. No IO, no async. Compiles to wasm32 and native.
  shared/       # API DTOs (serde) shared by api and app; depends on domain
  camdx/        # DataExchange trait + XRoadRestClient (real-shaped) + error mapping
  identity/     # IdentityProvider trait + CamDigiKey OIDC-like client
  api/          # Axum binary: routes, auth middleware, services, sqlx repo, SSE hub
  mock-camdx/   # Axum binary: fake CamDX security server + 3 provider services + fake CamDigiKey
  app/          # Dioxus binary: web + mobile UI, api-client, router, i18n
migrations/     # SQL
seed/           # personas.json: the single source for the mock services and the demo
e2e/            # Playwright golden-path test
docs/           # DECISIONS.md, API.md, DEMO.md, ARCHITECTURE.md
```

**Domain model (in `domain`, illustrative; refine but keep the spirit):**
```rust
pub enum ApplicationStatus { Draft, Submitted, Verifying, UnderReview, NeedsInfo, Approved, Waitlisted, Rejected, Withdrawn }
// Transitions live in ONE function: fn transition(from, Command, actor) -> Result<(ApplicationStatus, Event), TransitionError>.
// Illegal transitions are unrepresentable or return a typed error. Every transition emits an Event (append-only).

pub enum PovertyLevel { Level1, Level2 }
pub enum BacIIGrade { A, B, C, D, E, F }
pub enum Lookup<T> {
    Verified { data: T, source: SourceRef, fetched_at: OffsetDateTime, xroad_id: String },
    NotFound { source: SourceRef, fetched_at: OffsetDateTime, xroad_id: String },
    Unavailable { source: SourceRef, reason: UnavailableReason, retry_after: Option<Duration> },
}
pub struct Evidence { idpoor: Lookup<IdPoorRecord>, exam: Lookup<ExamResult>, enrollment: Lookup<Enrollment> }

pub struct Check { rule: RuleId, outcome: CheckOutcome /* Pass | Fail | Missing | NeedsHuman */, explain: MsgKey, evidence: Option<SourceRef> }
pub fn evaluate(program: &ScholarshipProgram, ev: &Evidence, today: Date) -> Evaluation; // { checks, priority_band, flags }
// Flags include: SelfDeclaredLowIncomeButNotInIdPoor, IdPoorExpired, EnrollmentNotActive, ServiceUnavailable.
```

**Consent and audit (non-negotiable):**
- `consents`: id, application_id, student_id, records[] (enum), purpose, granted_at, expires_at, revoked_at, channel (self | assisted{officer_id}).
- Every CamDX call **requires** a valid consent id. The `DataExchange` trait signature takes `&ConsentId`. Each call writes `data_access_log` (who/what system, which record, consent id, X-Road message id, at).
- Every committee view of an application detail also writes `data_access_log`.
- `application_events` is append-only (no UPDATE/DELETE in the repo layer).

**Tables:** users, scholarship_programs, applications, application_events, consents, verifications, data_access_log, decisions (reason required), notifications.

### 5. Simulated CamDX (X-Road style) and CamDigiKey

`mock-camdx` must **feel real** to judges. CamDX is based on X-Road; follow X-Road REST conventions (and check them against the official CamDX docs if any are available):
- Paths: `GET /r1/{instance}/{memberClass}/{memberCode}/{subsystem}/{service}?personal_id=…`, with instance `CAMDX-DEV` and member class `GOV`.
  - `/r1/CAMDX-DEV/GOV/MOP/IDPOOR/household-status`
  - `/r1/CAMDX-DEV/GOV/MOEYS/EXAM/bacii-result?year=2026`
  - `/r1/CAMDX-DEV/GOV/MOEYS/HEI/enrollment`
- Require the request header `X-Road-Client: CAMDX-DEV/COM/SCHOLARLINK/APP` (reject with 401 if missing) and a custom `X-ScholarLink-Consent` header.
- Return the response headers `X-Road-Id` (uuid) and `X-Road-Request-Id`, and log them.
- Realistic latency of 300–1200 ms per call (configurable), so the UI's progressive loading is visible in the demo.
- Failure injection per persona or by a query flag: timeout, 503, not found.
- **Fake CamDigiKey:** `/oauth/authorize` renders a clean page with a QR placeholder and a persona picker ("Approve as Sophea"). It redirects back with `code`. `/oauth/token` returns a signed `id_token` with `sub`, `personal_id`, `name_km`, `name_en`, `dob`, `gender`. The real integration replaces only the `identity` adapter.
- All data comes from `seed/personas.json`.

**Seeded personas (the demo depends on these):**
| Persona | IDPoor | BacII | Enrollment | Expected result |
|---|---|---|---|---|
| **Sophea** (Preah Vihear) | Level 1, valid | B | Active, Year 1 | All checks pass, high priority. **The hero of the demo.** |
| **Dara** (Phnom Penh) | Not found, but he self-declared a low-income household | A | Active | Flag: *self-declared low income, not in IDPoor*. A reviewer follows up. |
| **Bopha** (Kampot) | Level 2, **expired** | C | Active | Flag: *IDPoor expired, renewal guidance* |
| **Vichea** (Ratanakiri) | IDPoor service **times out** | B | Active | Shows "service unavailable, retrying" gracefully, then recovers |
| **Sokha** (Siem Reap) | Level 1 | B | **Deferred** | Flag: *enrollment not active* |
| Committee: `reviewer@scholarlink.test` / `chair@scholarlink.test` | | | | Seeded passwords documented in `docs/DEMO.md` |

### 6. API (REST + JSON, versioned `/api/v1`)

- Auth: `POST /auth/camdigikey/start` → `{authorize_url, state}` · `GET /auth/camdigikey/callback` → session · `POST /auth/committee/login` · `GET /me` · `POST /auth/refresh` and `POST /auth/logout` (W4)
- Student: `GET /programs` · `POST /applications` · `PATCH /applications/{id}` · `POST /applications/{id}/consent` · `POST /applications/{id}/verify` (triggers CamDX fetches; results stream over SSE) · `POST /applications/{id}/submit` · `GET /applications/{id}` · `GET /applications/{id}/timeline` · `GET /me/access-log` · `POST /consents/{id}/revoke`
- Committee: `GET /review/applications?program=&status=&flag=&q=&sort=&cursor=&limit=` → `{items, next_cursor}` · `GET /review/applications/{id}` (logs the access and includes `version`) · `POST /review/applications/{id}/decision {outcome, reason, expected_version}` · `POST /review/applications/{id}/reverify`
- Realtime: `GET /events` (SSE, scoped to the caller: a student only gets their own applications, reviewers and chairs get changes for programs they can review)
- Ops: `GET /ops/status` (W5, chair only, ministry and queue status); unversioned `GET /healthz` (liveness), `GET /readyz` (API initialization and DB availability), and internal `GET /metrics` (W5)
- Rules: typed error body `{code, message_key, details}`; role and resource authorization (student / reviewer / chair); rate limiting on auth routes; CORS allowlist in development; no PII in operational logs (log internal IDs only).

**Phase 1 handoff contract:**

- **Verification and submission.** Before submit, the application remains `Draft` while its record states resolve independently. With valid consent, submit can succeed while a required lookup is pending or `Unavailable`. It records the submission and moves the application to `Verifying`, outside the actionable reviewer queue. When all required lookups are definitive, it moves to `UnderReview`. If they were already definitive at submit, record the submission and advance to `UnderReview` immediately. `NotFound` is definitive and can trigger a flag for human review; a timeout is `Unavailable` and retries automatically. If consent expires or is revoked, stop further lookups under that consent and show that consent is needed; do not reject the application automatically.
- **Write retries.** Require `Idempotency-Key` on consent grant, submit, and decision. Scope it to the authenticated actor, operation, and target. A matching request replays its committed success for 24 hours; different input with the same key returns a typed `409`. The client uses a fresh key for a new user action and keeps its original key across retries. `verify` and `reverify` coalesce duplicate active verification work.
- **Reviewer concurrency and paging.** A decision updates only the supplied `expected_version`; a stale version returns a typed `409` distinct from a reused idempotency key. The client refreshes the detail, retains the draft reason, and asks the reviewer to reconsider before sending another decision. The queue cursor is opaque and tied to the current filters and sort; stable ordering includes an application ID tie-breaker.
- **Live updates and recovery.** Events carry scoped change hints, and authorized GET responses are the source of truth. Open the subscription before refreshing relevant snapshots, refresh again on reconnect, and reconcile hints that arrive during the refresh. If the server detects a missed-notification gap, it closes the affected streams so clients reconnect and resync. Clients do not depend on event replay for correctness.
- **Sessions and errors.** Write the browser and native CamDigiKey callback handoff, login, refresh, and logout shapes in `docs/API.md` before freezing the contract. The browser uses cookies, with an exact allowed `Origin` check on authenticated writes and browser session POSTs; validate the login `state` on the redirect callback. Native API calls use bearer tokens. Freeze the typed codes and Khmer/English message keys for consent required, session expired, idempotency-key reuse, and stale versions.

### 7. Design direction (Impeccable)

Use the installed **Impeccable** skill for all UI work (`/impeccable …`). Both surfaces are **Operate mode**: precision, restraint, scanability. Craft shows in typography, spacing, states and copy, not in decoration.

**Pinned brand (from our pitch deck; the brief wins):**
- Ink navy `#13213F` · warm paper `#F5F3EE` · signal orange `#E8833A` (with a darker orange for text on light backgrounds that meets WCAG AA). Orange is reserved for the **primary action and attention states**, never decoration.
- Status colours always pair with text and an icon, never colour alone.
- Typography: **Khmer-first.** Use **Kantumruy Pro** (Khmer + Latin) for the UI. Khmer text needs line-height ≥ 1.6, no letter-spacing, and no all-caps styling. Use tabular figures for dates and numbers. Check that Khmer subscript consonants (coeng) never clip in buttons or chips.

**Signature elements (what makes it ours):**
1. **The Verified Record row:** record name, value, source ministry, "fetched 10:42", and a short X-Road message id. It appears in the student consent preview, after verification, and in the committee evidence panel. This is the product's visual identity.
2. **Records arriving one by one:** after consent, each of the 3 records resolves in turn (pending → verified / not found / unavailable) with a calm, purposeful transition. This is the wow moment of the demo. Respect `prefers-reduced-motion`.
3. **The status timeline:** a vertical timeline of application events, shown identically to the student and the committee.

**Student (mobile, 360–430 px first):** one task per screen; progress shown as "Step 2 of 4"; the primary action pinned at the bottom in the thumb zone; 48 px touch targets; plain-language consent ("We will ask the Ministry of Planning for your IDPoor status, only for this scholarship, until 31 Mar 2027"); a language switch always reachable.
**Committee (desktop, 1280–1600 px):** a split view with a dense, sortable, filterable queue on the left (flag chips, priority, status) and the detail on the right, with the application and the evidence side by side; keyboard navigation (j/k to move, Enter to open); a decision bar where the reason is required; the flags summary at the top of the detail.

**Every screen needs:** loading (skeletons shaped like the content), empty, error (helpful, never blaming the student), offline, and long-Khmer-text states.

**Banned (AI slop):** purple/blue gradients, glassmorphism, neon glows, emoji as icons, a generic hero with three feature cards, cards inside cards, a giant rounded radius on everything, grey-on-grey low-contrast text, lorem ipsum, fake testimonials, decorative stock illustrations, centred-everything layouts, and a drop shadow on every element. Use one icon set (e.g. Lucide SVGs inlined) at a consistent stroke.

**Accessibility:** WCAG 2.2 AA contrast, visible focus rings, semantic HTML from RSX (`button`, `label`, `nav`, `main`), ARIA live region for the records arriving, and screen-reader labels in both languages.

### 8. i18n

Khmer (default) and English. Use typed message keys (an `enum MsgKey` in `domain`, with `km` and `en` tables checked at compile time so a missing translation fails the build). Format dates as `12 ធ្នូ 2026` / `12 Dec 2026`. Never concatenate translated fragments.

### 9. Quality gates (run them, don't just claim them)

- `cargo fmt --all` · `cargo clippy --workspace --all-targets -- -D warnings` · `cargo test --workspace` pass before every commit.
- Domain coverage: every state transition (legal and illegal), every eligibility rule, and every persona's expected result as a test.
- The API integration tests run against an in-process `mock-camdx`.
- e2e (Playwright, web): Sophea's golden path from sign-in to approved, plus Dara flagged.
- UI: after each screen, take Impeccable screenshots at **390 px and 1440 px** (`.claude/skills/impeccable/scripts/impeccable shot <url>`), look at them, and fix problems before moving on.
- No `unwrap()`/`expect()` outside tests and `main` setup. No secrets in the repo (`.env.example` only).

### 10. Working rules

- Work in phases. At the end of each phase: run the gates, update `PROGRESS.md` (done / next / known issues), and commit with a clear message.
- Keep the golden demo path working at all times. Never leave `main` broken.
- Don't add a dependency without a one-line reason in `docs/DECISIONS.md`.
- If a toolchain issue (Android SDK, NDK, signing) blocks you for more than 45 minutes, record it, fall back (web demo on a phone browser), and continue.
- `just dev` starts Postgres, mock-camdx, API, and app. Once the stack is ready, use `just seed` to reset local demo data.
- Fixed local ports on every laptop: api `3000`, mock-camdx `3001`, web app `8080`, Postgres `5432`.
- Two laptops work in parallel. Follow the ownership map and handoff tracker in `docs/WEB_APP_PLAN.md` and the Git workflow in `docs/TEAMMATE_WEB_PROMPT.md`. Never edit a file another track owns without asking first.

---

## B. Phase prompts

Paste them one at a time, after the Master prompt.

### Phase 0: scaffold and project memory
```
Phase 0. Save the Master prompt verbatim as CLAUDE.md at the repo root. Then:
1. Create the Cargo workspace and the crates exactly as in "Workspace layout", with workspace-level deps and lints (clippy pedantic as warn, unsafe_code forbid).
2. Add docker-compose.yml with postgres:16 (port 5432) and a justfile with: db, dev, seed, test, lint, web, android, e2e. Use the fixed ports from section 10. The Rust laptop owns these files after the split and coordinates changes to shared dev commands with the web laptop.
3. Add .gitignore, .env.example, README.md (what it is, how to run in 3 commands), PROGRESS.md, docs/DECISIONS.md.
4. Read PRODUCT.md for confirmed product context. Run /impeccable init only if it is missing. Use section 7 of the Master prompt for the pinned design constraints.
5. Make every crate compile with a hello-world. Check the Dioxus CLI version (`dx --version`) and record which `dx serve` / `dx bundle` platform flags it uses in docs/DECISIONS.md.
Run the gates and commit.
```

### Phase 1: domain and contracts (lock these before you parallelise)
```
Phase 1. Implement crates/domain and crates/shared:
- All types from the Domain model, the single transition() function with typed errors and emitted events, evaluate() with explainable Checks and Flags, and the typed MsgKey i18n with km/en tables.
- The shared API DTOs for every endpoint in section 6, plus the SSE event enum. Work through the Phase 1 handoff contract together, including the submit-during-outage transitions, idempotency, decision versions, cursors, live recovery, and browser and native sessions.
- Tests: every legal and illegal transition (use proptest for random command sequences: the state never becomes invalid), every rule, and one test per seeded persona asserting the expected evaluation result.
- Write docs/API.md from the DTOs. The Rust laptop publishes the API examples and seeds; the web laptop confirms the browser contract and builds matching fixtures. Pair on any app setup that affects both browser and native builds.
Both crates must build for wasm32-unknown-unknown too. Run the gates and commit. These contracts are now frozen; any later change needs a note in DECISIONS.md.
```

### Phase 2: simulated CamDX and CamDigiKey
```
Phase 2. Implement crates/mock-camdx per section 5 (X-Road-style paths and headers, latency, failure injection, a fake CamDigiKey authorize page with persona picker, a signed id_token). Load seed/personas.json (create it with the 5 personas + 2 committee users). Implement crates/camdx (the DataExchange trait taking &ConsentId, plus an XRoadRestClient that makes one attempt per call and maps timeouts to Unavailable) and crates/identity (the IdentityProvider trait plus a CamDigiKey OIDC-like client). The web API owns retry scheduling and circuit breaking. Provide a deterministic timeout-then-recover fixture for Vichea and a local, per-service failure switch for the IDPoor rehearsal. Make the fake authorize page clean and on-brand (navy/paper/orange, Kantumruy Pro); it will be seen in the demo. Add tests for each persona and each failure mode. Run the gates and commit.
```

### Phase 3: API server
For the two-laptop plan, the Rust laptop runs [W2 in the platform reference](TEAMMATE_WEB_PROMPT.md#w2-local-api-and-verification-replaces-build_prompt-phase-3) instead.

```
Phase 3. Implement crates/api: config (mock vs real adapters by env), the sqlx Postgres repo and migrations, auth (session JWT, roles, committee login with argon2), every route in section 6, consent enforcement before any CamDX call, data_access_log writes, the append-only event store, an SSE hub scoped per user, verification with concurrent fetches of the 3 records where each result is pushed over SSE as it arrives, and retry with backoff for Unavailable. Add integration tests driving the full Sophea and Dara flows against in-process mock-camdx. Run the gates and commit.
```

### Phase 4: design system (Impeccable)
```
Phase 4. /impeccable shape the ScholarLink design system for both surfaces (Operate mode), honouring the pinned brand and the banned list in CLAUDE.md. Produce:
- crates/app/assets/tokens.css: colour (with AA-checked pairs), type scale (Khmer-aware line-heights), spacing, radius, elevation (minimal), motion durations and easing, z-index.
- crates/app/assets/main.css: base, layout primitives, and the components: Button, Field, Select, Chip/Flag, StatusBadge, VerifiedRecordRow (all 4 states), Timeline, Stepper, Skeleton, Toast, EmptyState, ErrorState, LanguageSwitch.
- Matching Dioxus components in crates/app/src/components/. The web laptop builds Table, SplitView, DecisionBar, and Filters under crates/app/src/components/committee/ with committee-specific styles.
- A /styleguide route that renders every component in every state in km and en.
Take screenshots of /styleguide at 390 and 1440, run /impeccable critique on it, fix what it finds, then run /impeccable document to write DESIGN.md. Commit.
```

### Phase 5: student app
```
Phase 5. The web laptop builds the student browser flow in crates/app using the design-system components and shared typed API client:
Welcome (language choice, "Sign in with CamDigiKey") → CamDigiKey redirect and return → Scholarship list → Scholarship detail (who it's for, deadline, what records we'll check) → Consent (per record: ministry, purpose, expiry; plain language) → Verifying (the 3 VerifiedRecordRows resolve live over SSE; ARIA live region) → Review and submit → Status (timeline, live updates) → Who viewed my data (access log) → Settings (language, revoke consent).
Let the student submit while a record is still retrying, per the Phase 1 contract. Mobile-first at 360–430 px; it must also look intentional at 1440. Handle loading, empty, error, offline and long-Khmer states on every screen. After each screen take screenshots at 390 and 1440 and fix issues before the next one. Then run /impeccable audit and /impeccable clarify (UX copy in both languages). Run the gates and verify the local demo with the Rust laptop.
```

### Phase 6: committee app and live status
For the two-laptop plan, the web laptop uses [W3 in the platform reference](TEAMMATE_WEB_PROMPT.md#w3-committee-web-app-and-full-local-demo-replaces-build_prompt-phase-6) alongside the current web app plan.

```
Phase 6. Build the committee surface (desktop-first, still usable on a tablet): Login → Queue (dense sortable table: name, programme, priority, flag chips, status, submitted; filters; search; j/k keyboard navigation) → Detail split view (flags summary at top; application on one side, evidence VerifiedRecordRows with source, time and X-Road id on the other; the eligibility checklist with explanations; the timeline) → DecisionBar (Approve / Waitlist / Reject / Request info; reason required; confirmation) → the decision pushes live to the student over SSE.
Re-verify the button for Unavailable records. Make sure Dara's flag is unmissable but not alarmist. Screenshots at 1440 and 1024, then /impeccable critique and fix. Run the gates and commit.
```

### Phase 7: mobile build, hardening, polish and demo
```
Phase 7.
1. Mobile: build and run the app on Android (emulator or a USB phone) with the Dioxus CLI; point it at the API over the LAN (configurable base URL). Build iOS only if a Mac is available. If the Android toolchain blocks for more than 45 min, fall back to the web app on the phone browser without waiting for the web track’s PWA work, and note it.
2. /impeccable harden: network failures, SSE reconnect, expired session, double submit, revoked consent, extremely long Khmer names, slow 3G (throttle and check).
3. The web laptop runs /impeccable polish and audit on both browser experiences, measures browser delivery, and produces the release web build. The Rust laptop handles any native-only work.
4. Rerun the Playwright paths (Sophea approved, Dara flagged) together after changes that affect browser sessions. The web laptop owns e2e specs; the Rust laptop owns the server stack and docs/ARCHITECTURE.md.
5. Give the pitch and demo lead the browser and mobile setup, local seeded logins, and reset steps for docs/DEMO.md.
Run the gates, update PROGRESS.md, and commit.
```

### Stretch prompts (only if the MVP is demo-ready)
```
Stretch A. Telegram notifications: add a TelegramNotifier behind the Notifier trait (bot token from env), send status changes in the student's language, and fall back to in-app only if no token is set.
```
```
Stretch B. Assisted applications: an officer role that starts an application for a student present at the desk; consent captured with channel=assisted{officer_id}; the officer is shown in the student's access log.
```
```
Stretch C. Duplicate detection (same CamDigiKey sub applying to mutually exclusive programmes) as a committee flag, plus CSV export of decisions with reasons.
```

---

## C. Cut list if you fall behind (cut in this order)

1. iOS build → 2. Stretch features → 3. Two-replica scale-out, load testing, and the chaos segment → 4. Public deployment (use the local stack) → 5. PWA and native Android (use the phone browser) → 6. English translation completeness (keep Khmer and the key English screens). A public demo still requires the W4 security gate.

**Never cut:** records arriving live, Dara's flag, consent screen, "Who viewed my data", the decision with a reason updating the student live. Those five moments are the pitch.
