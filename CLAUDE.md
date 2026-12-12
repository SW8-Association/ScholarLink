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
| Styling | Plain CSS with design tokens in CSS custom properties (`app/assets/tokens.css`, `app/assets/main.css`). **No Tailwind, no component kit.** | Full control over craft; Impeccable can audit it |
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
| **Dara** (Phnom Penh) | Not found, but he self-declared a low-income household | A | Active | Flag: *self-declared low income, not in IDPoor*. The "caught the leak" moment. |
| **Bopha** (Kampot) | Level 2, **expired** | C | Active | Flag: *IDPoor expired, renewal guidance* |
| **Vichea** (Ratanakiri) | IDPoor service **times out** | B | Active | Shows "service unavailable, retrying" gracefully, then recovers |
| **Sokha** (Siem Reap) | Level 1 | B | **Deferred** | Flag: *enrollment not active* |
| Committee: `reviewer@scholarlink.test` / `chair@scholarlink.test` | | | | Seeded passwords documented in `docs/DEMO.md` |

### 6. API (REST + JSON, versioned `/api/v1`)

Auth: `POST /auth/camdigikey/start` → `{authorize_url, state}` · `GET /auth/camdigikey/callback` → session · `POST /auth/committee/login` · `GET /me`
Student: `GET /programs` · `POST /applications` · `PATCH /applications/{id}` · `POST /applications/{id}/consent` · `POST /applications/{id}/verify` (triggers CamDX fetches; results stream over SSE) · `POST /applications/{id}/submit` · `GET /applications/{id}` · `GET /applications/{id}/timeline` · `GET /me/access-log` · `POST /consents/{id}/revoke`
Committee: `GET /review/applications?program=&status=&flag=&q=&sort=` · `GET /review/applications/{id}` (logs the access) · `POST /review/applications/{id}/decision {outcome, reason}` · `POST /review/applications/{id}/reverify`
Realtime: `GET /events` (SSE, scoped to the caller: a student only gets their own applications, a reviewer gets their queue)
Ops: `GET /healthz` (liveness) · `GET /readyz` (DB + CamDX reachability)
Rules: typed error body `{code, message_key, details}`; role-based authorization in middleware (student / reviewer / chair); rate limiting on auth routes; CORS allowlist; no PII in logs (log ids, not names or national IDs).

### 7. Design direction (Impeccable)

Use the installed **Impeccable** skill for all UI work (`/impeccable …`). Both surfaces are **Operate mode**: precision, restraint, scanability. Craft shows in typography, spacing, states and copy, not in decoration.

**Pinned brand (from our pitch deck; the brief wins):**
- **Updated 2026-12-12 (product owner): navy + royal blue, clean.** Ink navy `#13213F` (shell, text) · royal blue `#3159D6` (primary action, links, focus, selection, progress; white text on it, 6.0:1) · clean cool canvas `#F5F7FB` with white surfaces. Royal blue is never decoration. Attention states (flags) use amber `#8A4B08` on `#FDF3E3`, always with an icon and words. The logo will be supplied later; the header keeps one brand-mark slot for it. Tokens live in `app/assets/tokens.css`.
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
- One command runs everything locally: `just dev` (or `make dev`) starts Postgres, mock-camdx, api and app together, after `just seed`.
- Fixed local ports on every laptop: api `3000`, mock-camdx `3001`, web app `8080`, Postgres `5432`.
- Two laptops work in parallel. Follow the ownership map and git workflow in `docs/TEAMMATE_WEB_PROMPT.md`. Never edit a file another track owns without asking first.
