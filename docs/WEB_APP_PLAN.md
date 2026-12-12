# ScholarLink web app: build plan and Rust handoff

**Decision:** The web laptop owns both browser experiences in Dioxus: the student application and the committee workspace. The other laptop owns the Rust backend and any native builds. The first shared release gate is the full demo on one local API replica.

## Ownership

| Owner | Scope |
|---|---|
| **Web laptop** | `crates/app/` browser routes, student and committee UI, shared UI components, plain CSS and tokens, Khmer/English UI copy, browser API client and synthetic fixtures, PWA assets, and Playwright specs in `e2e/`. |
| **Rust laptop** | `crates/api/`, `crates/camdx/`, `crates/identity/`, `crates/mock-camdx/`, migrations, verification jobs, auth and consent enforcement, audit, seed data, Compose, local stack commands, server deployment, observability, and any native-only build configuration. |
| **Pair on changes** | The workspace manifest and lockfile, `crates/domain/`, `crates/shared/`, `docs/API.md`, and Dioxus settings that affect both browser and native. The Rust owner publishes contract drafts and working examples; the web owner checks browser compatibility and reviews changes before they merge. |

The browser renders server decisions and verification state. Keep rule evaluation, roles and consent enforcement, idempotency, and audit history in the Rust service.

## Impeccable direction

Both surfaces are **Operate** mode. Use the [product brief](../PRODUCT.md) and the pinned brand in the [master prompt](BUILD_PROMPT.md): Kantumruy Pro, ink navy, warm paper, and signal orange for primary actions and meaningful attention states.

| Surface | Design brief |
|---|---|
| **Student** | One task per screen at 390 px. Put the next action within thumb reach. Show which records are requested, who provides them, and why. Make verification legible as each evidence row resolves. The status timeline and access log should answer what changed, why, and who saw the data. |
| **Committee** | Use a scannable split view at 1440 px and preserve the workflow at 1024 px. Keep the selected application’s flag, evidence, and checklist visible while reviewing. Keep standard keyboard access, with `j`/`k` and Enter as shortcuts outside input fields. Require a reason to decide. On a version conflict, refresh the evidence and preserve the draft reason. |

The shared visual signature is the verified record row: value or state, source, fetch time, and X-Road reference where present. Use text and an icon for status, announce changes accessibly, and respect reduced motion. Design and test loading, empty, slow, offline, expired session, revoked consent, retrying, reconnecting, and long Khmer text. Keep the browser code-first: shape the flow, build the slice, then critique and audit using real captures.

## Delivery order

| Step | Web laptop deliverable | Exit check |
|---|---|---|
| **0. Agree on the scaffold and API seam** | Pair on the Dioxus workspace, app routes, development API origin, and shared DTOs. Build one typed client boundary with fixture and live implementations; keep fixtures synthetic and visibly labeled in fixture mode. Adopt shared wire DTOs as soon as they land. | Both laptops agree how to start the browser and API independently. The frontend can show a fixture-based record without waiting for Postgres. |
| **1. Build the student slice** | Sign in → program → consent → record verification → submit → status timeline → access log. Work against fixtures first. | At 390 px, Sophea can complete the flow in Khmer. Vichea can submit during a timeout and see *Verifying*. Retry of the same submit uses the same idempotency key. |
| **2. Build the committee slice** | Sign in → queue and filters → application detail → records and checklist → decision with reason. Reuse the student evidence row and status timeline. | A reviewer can navigate by keyboard, read Dara’s flag as a request for follow-up, and approve Sophea with a reason. The stale-decision state preserves the reviewer’s reason. |
| **3. Run the full flow on the Rust stack** | Switch the Playwright demo to the live API. Verify auth, scoped SSE, reconnect snapshot refresh, and server audit evidence. | On one replica, Sophea’s approval and reason arrive live, Dara remains flagged for human review, and Sophea can see the committee detail access. Reconnect after a missed event and verify the status once more. |
| **4. Finish and deliver** | Capture the student at 390 px and the committee at 1024 and 1440 px. Run Impeccable critique and audit, fix blockers, rehearse once on a phone browser, and give the Rust laptop the tested release web build. | Core paths pass Playwright on the real local stack in Khmer and English. Keyboard and focus remain usable, and no critical accessibility or integration issues are open. |

If time gets tight, keep Steps 0–3 and the accessibility fixes. PWA install, system status, scale-out, load testing, and a public deployment come after the local demo. The PWA may cache the public app shell; authenticated application and evidence responses stay out of its cache.

## Rust handoff tracker

**Checked December 12, 2026:** `origin/main` at `d4ad521` contains the Phase 0/1 workspace and frozen API DTOs. The Rust laptop published [`core/phase-2-camdx` in PR #1](https://github.com/SW8-Association/ScholarLink/pull/1) at `2c199e4`. The [review requests changes](https://github.com/SW8-Association/ScholarLink/pull/1#pullrequestreview-6311742476) on mock operator controls, sandbox identity mapping, and SDK pagination. [PR #2](https://github.com/SW8-Association/ScholarLink/pull/2) at `7fa6d17` adds the shared design system on top of PR #1. [PR #3](https://github.com/SW8-Association/ScholarLink/pull/3) at `3cc3226` adds the student flow. A [second review](https://github.com/SW8-Association/ScholarLink/pull/3#pullrequestreview-6312050850) asks for submit, consent-scope, stale-consent and direct-submit fixes. None of these PRs implements the ScholarLink application API.

**Web progress:** [`web/committee-flow` in PR #5](https://github.com/SW8-Association/ScholarLink/pull/5) at `ab553fb` builds the committee queue on PR #3 and fixes the consent scope, stale-consent and rejected-submit issues raised in that review. The tab-local preview carries Sophea’s submission into the committee queue and returns the reviewer’s decision and access entry to the student view. Dara is pre-seeded for human review and Vichea waits outside the queue until recovery. Tests, WASM clippy, and a Playwright + axe pass at 390, 1024 and 1440 px are green on fixtures; live API handoffs are still pending. The earlier `web/committee-preview` (PR #2 base) and `web/student-slice` worktrees remain available.

| Rust-owned handoff | Evidence needed by the web laptop | Status |
|---|---|---|
| Scaffold and local development | Working `just dev` and `just seed`, API on `3000`, web on `8080`, browser dev origin configured. | Scaffold merged; full stack pending |
| Shared contracts | `docs/API.md` and shared DTOs: sample success/error bodies, routes, allowed roles, decision version, queue cursor, idempotency keys, and SSE reconnect behavior. | DTOs merged; browser session handoff and SSE reconnect need confirmation |
| Mock provider and seeds | Mock CamDX lookups and CamDigiKey persona picker, in-process fixtures, and deterministic timeout/recovery. | PR #1 open; changes requested |
| Shared design system | Queue, evidence rows, timeline, status badges, and decision bar. | PR #2 open; base for PR #3 and `web/committee-flow` |
| Browser sign-in | Student CamDigiKey callback through ScholarLink, committee login, session check via `/me`, and agreed expiry behavior. | Pending ScholarLink API |
| Student and verification | Seeded Sophea and Vichea, consent and per-record verification states, submit-during-outage behavior, status/timeline, and access-log APIs. | PR #3 open; fixture/browser verified, API pending |
| Committee review | Seeded Dara, queue and detail with version, mandatory reason, typed stale-decision `409`, and logged detail reads. | PR #5 draft; fixture/browser verified, API pending |
| Scoped live updates | Student sees only their own status changes; reviewers see their permitted queue. Missed hints recover from an authorized snapshot after reconnect. | Pending ScholarLink API |

Update this table on each backend handoff PR and before the joint demo. Record the PR or commit URL and distinguish **PR open**, **API verified**, and **browser verified**. Keep an issue open if the browser still relies on a fixture. Use `main` as the shared PR base.

For each handoff, post: `PR or commit · contract changes · run/seed instructions · evidence from API checks · browser scenario now unblocked`. The web laptop records the Playwright run or the exact blocker against the same ref. Use fixtures for slices whose live routes have not landed.
