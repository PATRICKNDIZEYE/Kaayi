# QaAI

QaAI is a Rust-first control plane for AI-assisted QA and UAT automation.

The initial stack is intentionally split by responsibility:

- Rust + Axum for the API, orchestration, and long-term control plane
- Postgres for persistence
- Redis for queues, caching, and run coordination
- A browser runner service later, likely Playwright-based, for deterministic web execution and artifact capture

## What is in place now

- Cargo workspace for the Rust services and shared crates
- `qaai-api` Axum service with project and test-run endpoints
- shared domain types for projects and queued test runs
- environment-driven configuration crate
- architecture and roadmap docs
- local infra bootstrap with Postgres and Redis

## Repo layout

- `apps/api`: Rust API service
- `crates/qaai-config`: environment and runtime configuration
- `crates/qaai-domain`: shared domain contracts
- `docs/architecture.md`: initial system shape
- `docs/roadmap.md`: near-term build sequence

## Run locally

1. Copy `.env.example` to `.env` if you want to override defaults.
2. Start dependencies:
   - `docker compose up -d`
3. Start the API:
   - `cargo run -p qaai-api`
4. Check health:
   - `curl http://127.0.0.1:3000/healthz`

## Initial API

- `GET /healthz`
- `GET /api/v1/projects`
- `POST /api/v1/projects`
- `GET /api/v1/test-runs`
- `POST /api/v1/test-runs`

## Next build targets

- persist projects, environments, and runs in Postgres
- add a run queue and worker handoff model
- introduce environment records and secret references
- scaffold the browser runner service for Playwright-based execution
- add a frontend console for onboarding and release visibility
