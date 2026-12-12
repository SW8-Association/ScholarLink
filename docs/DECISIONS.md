# Decisions

Append only. Prefix each entry with `[core]` or `[web]`. A new dependency needs a one-line reason here.

## [core] 2026-12-12: Phase 0 toolchain

- **Rust 1.100.1 stable**, installed with rustup (minimal profile, plus rustfmt, clippy and `wasm32-unknown-unknown`). Workspace uses **edition 2024** (the brief says 2021+) and resolver 3.
- **Dioxus CLI 0.7.12** (`dx`), installed with `cargo install dioxus-cli --locked`. Library: `dioxus = "0.7"` with the `router` feature. 0.8 is still alpha, so we stay on 0.7.
  - Web dev server: `dx serve --web --port 8080` (run in `crates/app`).
  - Android: `dx serve --android` / `dx bundle --android`. iOS: `--ios` (needs a Mac). `--platform <web|ios|android|…>` is the long form.
  - The app crate has features `web` (default) and `mobile`. Mobile builds pass `--no-default-features --features mobile`.
- **just 1.59.0** as the task runner.
- **Postgres via docker compose or podman.** This laptop has podman 6 without a compose provider, so `just db` falls back to `podman run` with the same image, volume and port.
- The UI assets live at `crates/app/assets/` (the brief's `app/assets/` means the app crate).

## [core] 2026-12-12: Workspace lints

- `clippy::pedantic` at warn, which makes it an error under the `-D warnings` gate. `module_name_repetitions`, `must_use_candidate` and `missing_errors_doc` are allowed (noise for a hackathon). `unwrap_used` and `expect_used` warn, enforcing "no unwrap/expect outside tests and main setup".
- `clippy.toml` whitelists product names (CamDX, CamDigiKey, IDPoor, BacII, MoEYS) for `doc_markdown`.
- `[workspace.lints.cargo] unused_workspace_dependencies = "allow"`: the shared dependency versions are declared once up front, ahead of the phase that first uses each.

## [core] 2026-12-12: Dependencies declared at workspace level

All reasons are one line, as required:
- `serde`, `serde_json`: DTOs and the JSON wire format shared by api and app.
- `uuid`: typed ids. Workspace-wide it only has `serde`; server crates add `v7` (time-ordered ids), so the wasm builds don't need getrandom.
- `time`: dates and timestamps (chosen over `chrono`; works on wasm32 with serde). `serde-human-readable` makes `Date` serialize as `2026-12-12`; timestamps use RFC 3339.
- `thiserror` / `anyhow`: typed errors in libraries / error plumbing in binaries.
- `tracing`, `tracing-subscriber`: structured logs without PII.
- `tokio`, `axum`, `tower`, `tower-http`: the api and mock-camdx servers (CORS, trace, compression, request id).
- `sqlx` (Postgres, runtime queries): database access and migrations.
- `jsonwebtoken`: session tokens and the simulated CamDigiKey `id_token`.
- `argon2`: committee password hashes.
- `async-trait`: object-safe async port traits (`DataExchange`, `IdentityProvider`, `Repo`).
- `futures`: joining concurrent CamDX fetches and SSE streams.
- `reqwest` (rustls): HTTP client for CamDX and CamDigiKey, native and wasm.
- `dioxus` (router): the UI for web and mobile.
- `proptest`: property tests for the state machine and rules.

Version numbers for server crates are checked when each is first compiled (Phases 2 and 3). Bump them there if a newer major works.

## [core] 2026-12-12: Official CamDX Hackathon sandbox exists; add it as a third CamDX adapter

The organisers run a **CamDX Hackathon Sandbox API** at `https://sbh-api.tsc.gov.kh` (OpenAPI 3.1, v0.4.0, a synthetic dataset frozen 2026-12-02; it does not connect to live CamDX). The spec is saved at `docs/reference/camdx-sandbox-openapi.json`. Our token works (checked with three read-only GETs).

How it differs from our X-Road-style mock:
- Auth: `Authorization: Bearer camdx_<32 chars>`. There are no `X-Road-Client` or `X-Road-Id` headers.
- Paths: `/{agency}/open-api/v1/{resource}`, GET only. The list envelope is `{items,total,limit,offset}`; errors are `{code,message,correlation_id}`.
- IDPoor: `GET /mop/open-api/v1/coverages?programme_code=IDPOOR&household_id=…` (or `/moi/open-api/v1/people/{id}/coverages`, or `/households/{id}/coverages`). The status is `ELIGIBLE | NOT_ELIGIBLE | UNKNOWN | PENDING | EXPIRED` with `valid_until`. **There is no Level 1/2 field.**
- BacII and enrollment: one resource, `GET /moeys/open-api/v1/education-records?person_id=…` (or `/moi/open-api/v1/people/{id}/education-records`). `record_type` is `BACII | ENROLLMENT`; `result` is `PASS | FAIL | ENROLLED | NOT_ENROLLED | UNKNOWN`; `grade` is optional; `academic_year` looks like `2025-2026`. There are no subject grades.
- People (identity): `/moi/open-api/v1/people/{id}` has `full_name_kh`, names in both languages, `dob` and `gender`.

Decision:
- Keep **`mock-camdx` (X-Road style) as the default demo adapter**. It's under our control: personas, latency, failure injection for the Vichea "service unavailable" moment, and the X-Road message ids the brief wants on each Verified Record row.
- Add a **`CamdxSandboxClient`** behind the same `DataExchange` trait (Phase 2, `crates/camdx`), selected with `CAMDX_MODE=sandbox`. It maps the sandbox shapes to `Lookup<T>` and uses the response `correlation_id` (or a generated id) as the message reference. Pitch line: "the same adapter already talks to the official CamDX sandbox".
- **Domain impact (Phase 1):** `IdPoorRecord.level` is `Option<PovertyLevel>`, because the sandbox gives no level. `ExamResult.subjects` may be empty. Eligibility rules treat "IDPoor valid, level unknown" as a pass with a standard priority band.
- **Secrets:** the token is only in the git-ignored `.env` (`CAMDX_SANDBOX_TOKEN`); `.env.example` has an empty placeholder. Never log it.
- `https://data.mef.gov.kh/` (MEF open data portal) has no education or poverty data. At most it's useful for province, district and commune reference lists later. Not used for now.

## [core] 2026-12-12: Phase 1 contracts (domain and shared). Now frozen.

These refine the illustrative domain model in CLAUDE.md. Any later change to them needs its own PR and an entry here.

- **`Lookup<T>` has a fourth state, `Pending { source }`**, so the Verified Record row's four states (pending, verified, not found, unavailable) come straight from the type. `retry_after: Option<Duration>` became `retry_after_secs: Option<u32>` (plain JSON, no duration encoding).
- **`SourceRef { record, ministry, service: String }`.** `service` is the X-Road service id (`CAMDX-DEV/GOV/MOP/IDPOOR/household-status`), or the sandbox resource when `CAMDX_MODE=sandbox`.
- **IDPoor shape follows the official sandbox:** `IdPoorStatus = eligible | pending | not_eligible | expired`, `level: Option<PovertyLevel>`, `assessed_on: Option<Date>`, `valid_until: Date`. An eligible record past `valid_until` counts as expired.
- **`evaluate(program, declaration, evidence, today)`** takes the student's `Declaration` too: Dara's flag compares the claim ("low-income household") with the evidence. Rules: `idpoor_status` (only for low-income-targeted programmes), `bacii_minimum_grade`, `enrollment_active`. Outcomes are `pass | fail | missing | needs_human`; "not found in IDPoor" and "expired" are `needs_human`, never `fail`. Priority comes from IDPoor alone: `high` (Level 1), `medium` (Level 2 or no level), `standard`, `undetermined`.
- **State machine:** verification for the student happens in **Draft** (`POST /verify` fetches and streams records without changing status), so the student sees their records before submitting. After submit, the worker drives `submitted → verifying → under_review` and stays in `verifying` (event `verification_retry_scheduled`) while a service is unavailable. A `waitlisted` application can still be approved or rejected. Reasons are required for `decide` and `request_info`: trimmed, 1–2000 characters. Withdraw is allowed from any non-terminal status. Non-transition facts (`created`, `consent_granted`, `consent_revoked`, `record_resolved`) are events too, so the timeline is complete.
- **Roles:** `student`, `reviewer`, `chair`, `officer` (stretch, acts for the student), `system`. The domain checks the role only; the api checks ownership (a student acts on their own application only).
- **Routes added** to section 6 (additive): `GET /programs/{id}`, `GET /applications` (mine), `POST /applications/{id}/info` (stretch), `POST /applications/{id}/withdraw`. The decision body is `{ action: approve|waitlist|reject|request_info, reason, expected_version? }`.
- **Wire naming:** `snake_case` everywhere; IDPoor and BacII are always `idpoor` and `bacii` (never `id_poor` or `bac_i_i`).
- **Errors:** `ApiError { code, message_key, details? }`, with one HTTP status per code (see `docs/API.md`). Missing or inactive consent is `428 Precondition Required`; illegal transitions, conflicts and duplicates are `409`.
- **i18n:** one `messages!` table, where each row is `Key => "km", "en";`, so a missing translation is a compile error. Tests check that placeholders match across languages, that Khmer strings contain Khmer script, and the dignity rules ("poor student" and "very poor" never appear). The `rejected` status shows as "Not approved" / "មិនបានអនុម័ត". Adding a `MsgKey` is not a contract change.
- **`domain` feature `fixtures`:** the seeded programme and the 5 personas as Rust values, for tests in other crates. `seed/personas.json` (Phase 2) must match them.
- **Dev dependency `proptest`** (domain): random command sequences for the state machine.
- **`clippy.toml`:** `allow-unwrap-in-tests` and `allow-expect-in-tests`, matching the rule "no unwrap outside tests and main setup".

## [core] 2026-12-12: Phase 2 (mock-camdx, camdx, identity)

- **`domain::PersonalId`** (additive, not a contract change to existing types): a national ID newtype whose `Debug` and `Display` print `•••• 5123`. Only `expose()` gives the raw value, used for the outgoing CamDX query and the DB. This makes "no PII in logs" the default.
- **`camdx` crate:** `DataExchange` takes `&Subject` and `&ConsentId` on every call and never returns an error: infrastructure failures become `Lookup::Unavailable { reason, retry_after_secs }`, so the student is never blamed. A 504 maps to `timeout`; a 429 or 5xx maps to `service_error`, with `Retry-After` or 5 s; any other 4xx, or a response without `X-Road-Id`, maps to `bad_response` (no retry, a bug on our side). `XRoadRestClient` logs record, status and message ids only.
- **Sandbox adapter (`CAMDX_MODE=sandbox`):** person → households → IDPoor coverage, and education-records for BacII and enrollment. The sandbox has no subject grades, programme or year of study, so `subjects` is empty, `programme` is empty `LocalizedText`, and `year_of_study = 0` means "not provided"; the UI must show "not provided" for these. Our personas map to sandbox people through `sandbox_person_id` in `seed/personas.json` (only Sophea → `PERSON-0048` for now). `xroad_id` is `sandbox/{correlation or record id}`. The live test is `#[ignore]` and needs `CAMDX_SANDBOX_TOKEN`.
- **`identity` crate:** an OIDC-like code flow. The id_token is HS256 (shared secret `MOCK_IDTOKEN_SECRET`) with `iss`/`aud`/`exp`/`nonce` checked. HS256 is good enough for a simulator; real CamDigiKey replaces the adapter (it would use RS256 with JWKS).
- **`mock-camdx` is a lib plus a bin,** so api integration tests can start it in-process (`mock_camdx::start`, port 0). Its `seed` module is the single parser for `seed/personas.json`, embedded at build time; the api reuses it for `just seed` (Phase 3).
- **Failure injection**, in priority order: a service switched off through `POST /admin/services/{record}/down` → 503; then the `?fail=timeout|503|not_found` query flag; then per-persona rules in the seed (Vichea: IDPoor times out on the first 2 calls, then recovers). `POST /admin/reset` restores the seeded state, so the demo can run again. The admin routes exist only in the mock.
- **The simulated CamDigiKey page** is labelled "Simulation / ការធ្វើត្រាប់" in the header and the footer, uses our brand (not CamDigiKey's), and only accepts registered `client_id` + `redirect_uri` pairs (any other pair → a 400 page, never a redirect). Codes are single-use and live 120 s.
- **Fonts:** Kantumruy Pro (SIL OFL 1.1, variable 300–700, Khmer, Latin and Latin-ext subsets) is self-hosted in `crates/app/assets/fonts/` with `OFL.txt`. There's no Google Fonts call, so it works offline at the venue. mock-camdx embeds the same files.
- **Trace spans log the path only**, never the query string, because CamDX queries carry `personal_id`.
- **New deps:** `async-trait` (object-safe async ports: `dyn DataExchange`, `dyn IdentityProvider`); `jsonwebtoken` in identity and the mock (id_token); `reqwest` in camdx and identity (the HTTP clients; the mock's tests use it too); `tower-http` `trace` in the mock (request spans); `tracing-subscriber` in the mock binary; `uuid` v4 (oauth codes) and v7 (X-Road message ids).

## [core] 2026-12-12: Phase 4 (design system)

- **Direction is pinned by CLAUDE.md §7** (confirmed with the user): navy / paper / orange, Kantumruy Pro, Operate mode, and the Verified Record row as the signature. There was no look exploration. The direction contract lives in `.impeccable/surfaces/crates-app-src-main-rs.md`.
- **Colour pairs were measured, not guessed** (the values are in the `tokens.css` header): ink on paper 14.4:1, secondary text 6.8:1, orange text `#A84E0B` 5.0:1 on paper, and navy text on the orange primary button 5.9:1. **White on orange fails AA**, so the primary button always has navy text, and its hover state is *lighter* orange, so contrast goes up instead of down.
- **State colours** (success green, danger red, info slate, attention orange) only ever appear with an icon and words. "Not found" is neutral grey, never red: it's a reviewer's question, not a rejection. "Service not responding" is slate (calm, temporary), never red.
- **Fonts load from Rust:** `@font-face` rules are generated in `main.rs` from `asset!()` URLs, because Dioxus hashes asset file names and plain `url()` in a CSS file would break. The fonts are split by script with `unicode-range`, and the Khmer subset is preloaded.
- **Components take domain types:** `StatusBadge(ApplicationStatus)`, `PriorityBadge(PriorityBand)`, `FlagNotice(Flag)`, `Timeline(Vec<TimelineItem>)` (`From<&shared::TimelineEntry>`), `DecisionBar` emits `(shared::ReviewAction, String)`, and `RecordView::{idpoor, exam, enrollment}` build a row from `Lookup<T>`. That keeps the student and committee screens consistent by construction.
- **Record arrival:** each row is keyed on its state, so the arrival animation (420 ms, ease-out, opacity + 6 px rise + clip) plays once per state change, and only when `animate` is set (the verifying screen). Everything is off under `prefers-reduced-motion`. A polite live region (`RecordsLive`) announces progress.
- **New `MsgKey`s** (additive): UI chrome, the not-found explanation, records progress, decision hint and submit, queue and student empty states.
- **`app` depends on `domain` with `fixtures`**: `/styleguide` renders the seeded personas, so every state is shown with real demo data. Its few styleguide-only labels go through `i18n::bi()`; product copy always uses `MsgKey`.
- **New dep:** `time` in app (dates for the timeline and records; already a workspace dependency).
- **Fix: `profile.wasm-release` no longer sets `strip = true`.** It removed the custom sections wasm-bindgen reads, so `dx build --web --release` failed. wasm-opt still shrinks the binary.
- `dioxus` stays at 0.7.10. 0.7.12 (matching `dx` 0.7.12) needs a newer `rust-version` than the workspace's 1.85. `dx` warns about the mismatch, but builds work.
- **Screenshots:** this laptop has no Chromium, so `impeccable shot` can't run. Headless Firefox's `--screenshot` fires before WASM renders (you get a blank page). We capture through Firefox's WebDriver BiDi instead (a small Node script: navigate, wait, then capture), which also collects console errors.

## [core] 2026-12-12: Phase 5 (student flow)

- **The student screens run on an in-browser stand-in for the API** (`crates/app/src/student/stub.rs`), because Laptop 2's API (W2) isn't on `main` yet and `app/src/api_client/` belongs to Laptop 2. The stand-in uses the frozen `shared` DTOs, the domain fixtures and the real `domain::transition`, and its function names follow the REST routes. At the integration check, each call becomes the matching `api_client` call and the file is deleted. It's marked with a `shortcut:` comment.
- **One client-side store** (`student/store.rs`, a `GlobalSignal`) holds the student's applications, timelines and access log. `Store::apply(ServerEvent)` is the only way events change it: the stand-in uses it today, and the SSE handler will use it at integration. Screens use `use_resource` only for loading and error states, and read live data from the store, so a record arriving or a status change re-renders every screen that shows it.
- **Sign-in before integration:** `/?persona=dara` picks the demo student (empty means Sophea). The real CamDigiKey redirect (the persona picker page in mock-camdx) needs the API's callback, so it comes with the integration.
- **Steps:** consent (1 of 3) → records arriving (2 of 3) → check and submit (3 of 3). Records are fetched in Draft, so the student sees them before submitting. Submitting runs Submit → BeginVerification → RecordsSettled (or VerificationDeferred while a ministry is down), as in the state machine. A ministry that is down never blocks the student: Continue is enabled once every record has either answered or is being retried.
- **New deps (app):** the `time` `wasm-bindgen` feature (`OffsetDateTime::now_utc` on wasm32; `js-sys` was already in the tree), and `uuid` (stand-in ids; already a workspace dependency). Timers in the stand-in use `document::eval` + `setTimeout`, which works on web and in the mobile webview without another crate.
- **New `MsgKey`s** (additive): welcome, navigation, programme detail, consent, records, submit, status notes, access log, settings and consent withdrawal.
- `record_views()` moved from the styleguide to `components::record`, so the screens and the styleguide share it.

## [core] 2026-12-12: Brand palette moves to navy + royal blue

- **Owner decision:** the product owner asked for navy blue and royal blue, "clean, premium, not AI slop". This replaces the orange signal colour and the warm paper from the pitch deck. CLAUDE.md §7 is updated to match.
- **Roles:** navy `#13213F` stays for the shell and text. Royal blue `#3159D6` is the primary action, links, focus ring, selection and progress, with white text on it (6.0:1). Hover and active states get darker. The canvas becomes a cool off-white `#F5F7FB` with pure white surfaces and cool hairlines. Attention states (flags, a record that needs a reviewer's eye) move to amber `#8A4B08` on `#FDF3E3`, always with an icon and words, so attention never looks like the brand colour.
- **Token names are now semantic** (`--primary*`, `--attention-*`, `--canvas`) instead of colour names (`--orange*`, `--paper`). Radii go up one step (md 12 px, lg 16 px) for a softer, cleaner surface. All pairs were measured; the numbers are in the `tokens.css` header.
- **Shared-file change:** `tokens.css` and CLAUDE.md are shared, so this ships as its own small PR, merged before the student design rework that builds on it. Laptop 2: use `--primary`, `--attention-*` and `--canvas`; the old `--orange*` and `--paper` names no longer exist.
