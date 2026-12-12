---
version: 1
slug: "crates-app-src-main-rs"
primary_target: "crates/app/src/main.rs"
related_targets: []
---

# Surface brief: ScholarLink design system (student + committee)

- **Scope:** design tokens (`crates/app/assets/tokens.css`), component CSS (`main.css`), Dioxus components (`crates/app/src/components/`), and a `/styleguide` route rendering every component in every state in km and en. Both surfaces, Operate mode.
- **Audience and job:** students on Android phones (360–430 px, slow networks, Khmer first) applying in under 5 minutes; committee reviewers at 1280–1600 px desktops working a queue of hundreds.
- **Proof:** every verified value carries ministry, fetch time and an X-Road message id; status always as text + icon + colour.
- **Constraints:** WCAG 2.2 AA, 48 px touch targets, Khmer line-height ≥ 1.6, no letter-spacing or caps on Khmer, coeng must not clip, tabular figures, prefers-reduced-motion, self-hosted Kantumruy Pro, no component kit, Lucide icons inline.
- **Open decisions left to screen phases:** screen layouts (Phase 5 student, W5 committee).

## Direction contract

- **THESIS:** A records desk, not a form. The interface shows government facts arriving with their provenance, and refuses the category default of upload boxes, document thumbnails and grey admin chrome.
- **OWN-WORLD:** Ink navy shell and type on warm paper; warm white working surfaces with fine warm-grey rules; signal orange only on the one primary action and on attention states (flags, needs-human); verified green, not-approved red and retrying slate appear only as paired icon+text states. Kantumruy Pro throughout, one family, a tight 1.125–1.2 scale. Square-ish 8–12 px radii, almost no shadow.
- **STORY:** The student sees exactly which ministry will be asked for what and until when, watches each record resolve, and follows one timeline. The reviewer scans flags and priority, opens the evidence beside the application, and records a reasoned decision.
- **FIRST VIEWPORT:** For the styleguide: a navy top bar with product name, surface switch (student/committee) and language switch; below it, the Verified Record row in all four states leads, followed by buttons, fields, chips, timeline, stepper, table, split view and decision bar sections.
- **FORM:** seed: none (pinned) — "Ink navy #13213F · warm paper #F5F3EE · signal orange #E8833A… Orange is reserved for the primary action and attention states, never decoration… Typography: Khmer-first. Use Kantumruy Pro… The Verified Record row… is the product's visual identity." (CLAUDE.md §7, confirmed by the user 2026-12-12)
- **FINISH:** "unreviewed and undocumented is unfinished; this build ends with the finish review, the verdict, DESIGN.md, and every shipping raster carrying its provenance"
