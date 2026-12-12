# Product

<!-- impeccable:product-schema 1 -->

## Platform

web

## Stack

Dioxus with Rust and WASM for both browser experiences. The separate Rust server exposes a versioned JSON and SSE API. Any native work belongs to the Rust track.

## Users

- Cambodian scholarship applicants sign in, understand and grant consent, apply, and follow their status. They may be using a low-cost phone on a slow connection. The browser experience defaults to Khmer and also supports English.
- Committee reviewers work through a queue, compare evidence to the scholarship’s criteria, and record decisions with written reasons.

## Product Purpose

Help students apply for scholarships using records the government already holds. The demo uses simulated CamDigiKey sign-in and simulated CamDX lookups for IDPoor, BacII exam results, and enrollment.

## Product Principles

- Make consent specific to the record, purpose, and duration. Let students see who accessed their data.
- Show where every record came from and when it was fetched. Keep a missing record distinct from a service outage.
- A human decides. An IDPoor mismatch asks for follow-up; it never rejects a student automatically.
- Let applicants submit while a verification service is unavailable. Explain that checks are still running and update the application when they finish.

## Accessibility & Inclusion

Target WCAG 2.2 AA. Support both languages across the core browser flow, preserve Khmer text at narrow widths, and make the committee workflow usable with a keyboard.
