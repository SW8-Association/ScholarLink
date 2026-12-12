# ScholarLink

Students from low-income families apply for a scholarship once, signing in with **CamDigiKey**. ScholarLink fetches the records the government already holds (IDPoor status, the BacII result and university enrollment) through **CamDX**, so committees decide on verified data instead of photocopies.

CamDX Hackathon 2026 · Team Icon Sticc, SETEC Institute.

## Run it in 3 commands

```sh
cp .env.example .env      # then fill in the secrets
just seed                 # start Postgres, migrate, load the demo personas
just dev                  # mock-camdx :3001 · api :3000 · web app http://localhost:8080
```

You need: Rust (stable, with the `wasm32-unknown-unknown` target), [`just`](https://github.com/casey/just), the Dioxus CLI (`cargo install dioxus-cli --locked`), and Docker or Podman for Postgres. Without either, point `DATABASE_URL` at a hosted Postgres.

## Layout

| Path | What |
|---|---|
| `crates/domain` | Pure rules: types, the application state machine, eligibility checks, i18n keys |
| `crates/shared` | API DTOs shared by the server and the app |
| `crates/camdx` | `DataExchange` port and the CamDX clients |
| `crates/identity` | `IdentityProvider` port and the CamDigiKey client |
| `crates/api` | Axum API server |
| `crates/mock-camdx` | Simulated CamDX (X-Road style) and CamDigiKey |
| `crates/app` | Dioxus UI for web and mobile |
| `migrations/`, `seed/`, `e2e/`, `docs/` | SQL, demo personas, Playwright, docs |

## Other commands

`just test` runs all quality gates (fmt, clippy `-D warnings`, tests, the wasm32 build) · `just lint` · `just web` · `just android` · `just e2e`.

Read `CLAUDE.md` for the full brief, `PRODUCT.md` for the product truth, `docs/DECISIONS.md` for decisions, and `PROGRESS.md` for status.
