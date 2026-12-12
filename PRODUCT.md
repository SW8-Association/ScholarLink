# Product

<!-- impeccable:product-schema 1 -->

## Platform

web

(One Dioxus codebase. It ships as a web app (WASM) and inside an Android/iOS webview shell, which is still `web` for design purposes. The student surface is mobile-first; the committee surface is desktop-first.)

## Users

- **Student from a low-income family** (primary). Usually on an Android phone, often on slow 3G/4G, reading Khmer first. Job: sign in once with CamDigiKey, understand exactly what will be shared and why, consent, apply in under 5 minutes, follow the status, and get the decision without travelling to an office. Demo persona: Sophea, 18, Rovieng district, Preah Vihear. IDPoor Level 1, BacII grade B, first year at a university in Phnom Penh.
- **Committee reviewer** (primary). Works at a desktop browser through a queue of hundreds of applications. Job: see each application next to the verified records, spot problems fast, and decide with a written reason. The committee also has a chair role.
- **Assisted-application officer** (secondary, stretch). School, university or commune staff who apply on behalf of a student who is present, with the student's consent and the officer's identity logged.

## Product Purpose

Students apply for a scholarship once, signing in with CamDigiKey. ScholarLink fetches the records the government already holds through CamDX (IDPoor status from the Ministry of Planning, the BacII result from MoEYS, university enrollment), so committees decide on verified data instead of photocopies.

Today a student hands in a form, a 4×6 photo, receipt copies, a "poor priority" form and letters confirmed by the commune office. Committees still can't verify need, and places meant for students from low-income families leak to better-off applicants.

Success in the demo: Sophea applies from her phone in under 5 minutes, the three records arrive live, the committee approves her with a written reason, and her phone updates live. A better-off applicant (Dara) who self-declared low income but isn't in IDPoor gets flagged for a person to review.

## Positioning

ScholarLink doesn't collect documents. It brings in records the government already holds, through CamDX (X-Road), with the student's consent for each record. Every verified value carries its source ministry, the time it was fetched and an X-Road message id. Moving from the simulation to real CamDX means swapping one adapter plus CamDX member registration.

## Operating Context

- Students: phones in provinces, patchy mobile data, Khmer UI by default, often the first time they've applied for anything online.
- Reviewers: office desktops at 1280–1600 px, long sessions working through a queue, keyboard-heavy work.
- Demo context: a 3-minute live pitch to CamDX Hackathon 2026 judges, some of them from government ministries. One phone (student) and one laptop (committee) are on screen together.
- Hackathon scope: real CamDX and CamDigiKey are simulated behind adapter interfaces (`mock-camdx`).

## Capabilities and Constraints

- MVP flow: CamDigiKey sign-in (simulated) → scholarship list → consent → records fetched live through simulated CamDX → submit → committee queue → detail with evidence → decision with reason → the student sees the update live → the student's "Who viewed my data" log. Khmer and English.
- Records (MVP): IDPoor status (found / not found / expired; Level 1 or 2; valid until), BacII result (year, candidate number, grade A–F, subject grades), university enrollment (institution, programme, year, active / deferred / withdrawn).
- Application states: Draft, Submitted, Verifying, Under review, Needs info, Approved, Waitlisted, Rejected, Withdrawn.
- Stretch: Telegram notifications, assisted applications, duplicate detection, request-more-info loop, appeals, CSV export.
- Out of scope: real CamDX/CamDigiKey connectivity, payments, OCR, native iOS without a Mac.
- Terminology: "students from low-income families", never "poor students". "No photocopies of records the government already holds", not "no documents".

## Brand Commitments

- Name: ScholarLink. Team Icon Sticc, SETEC Institute.
- Pinned palette from the pitch deck (binding): ink navy `#13213F`, warm paper `#F5F3EE`, signal orange `#E8833A`, plus a darker orange for text on light backgrounds that meets WCAG AA. Orange is reserved for the primary action and attention states, never decoration.
- Pinned typeface (binding): Kantumruy Pro for Khmer and Latin.
- Signature elements: the Verified Record row (record, value, source ministry, fetch time, short X-Road message id), records arriving one by one after consent, and one status timeline shown identically to students and the committee.
- Voice: plain, calm, respectful. Poverty status is a neutral verified fact. Never blame the student for infrastructure failures.
- Banned: purple/blue gradients, glassmorphism, neon glows, emoji as icons, a generic hero with three feature cards, cards inside cards, a giant radius on everything, grey-on-grey text, lorem ipsum, fake testimonials, decorative stock illustrations, centred-everything layouts, a shadow on every element.

## Evidence on Hand

- Seeded personas in `seed/personas.json` (Sophea, Dara, Bopha, Vichea, Sokha, plus two committee users). These are demo fixtures and must be labelled as such, never presented as real people.
- No sourced statistics, survey results, testimonials or pilot partners exist yet. Don't fabricate any. Placeholders must stay visibly marked until the team supplies real, sourced numbers.

## Product Principles

1. **People decide.** Show an explainable checklist, never an opaque auto-rejection. "Not found in IDPoor" is a flag for a reviewer, not a rejection.
2. **Never blame the student for infrastructure.** If a ministry service is down, the application waits in Verifying and retries.
3. **Privacy by design.** Consent for each record and purpose, minimum data, an append-only audit log, and a "Who viewed my data" page.
4. **Dignity.** Respectful language. Poverty status is a neutral fact, not a label.
5. **Verified over claimed.** Every record shows where it came from and when.

## Accessibility & Inclusion

- WCAG 2.2 AA contrast, visible focus rings, semantic HTML, an ARIA live region for records arriving, and screen-reader labels in both languages.
- Khmer-first typography: line-height of at least 1.6, no letter-spacing, no all-caps, and subscript consonants (coeng) must never clip in buttons or chips. Tabular figures for dates and numbers.
- 48 px touch targets on the student surface. Status is never shown by colour alone. Respect `prefers-reduced-motion`.
- Design for slow networks: skeletons, offline states, and nothing that requires a fast connection to understand your status.
