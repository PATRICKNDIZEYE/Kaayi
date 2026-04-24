# Architecture

## Product boundary

QaAI is being built as an evidence-first release verification platform for login-based web applications.

The system is split into two major planes:

1. Control plane
   - tenant-aware API
   - configuration, environments, and role metadata
   - run scheduling and orchestration
   - reporting and release-readiness summaries
2. Execution plane
   - isolated browser workers
   - deterministic scenario execution
   - screenshot, video, trace, and log collection
   - retries and flake classification

## Why Rust first

Rust is the right fit for the long-lived backend pieces:

- API and orchestration services
- queue consumers
- reporting pipelines
- secrets-aware infrastructure components
- high-concurrency scheduling and artifact metadata processing

## Why not pure Rust for browser execution

The browser automation ecosystem is materially stronger around Playwright today. The likely production shape is:

- Rust control plane
- Playwright-based runner service for browser execution
- clear contracts between the two using stable JSON payloads or gRPC later if needed

That gives us strong backend reliability without forcing the weakest part of the stack into Rust prematurely.

## Current service boundaries

### `qaai-api`

Responsibilities:

- expose project and run APIs
- validate contracts
- create queued run records
- become the future integration point for auth, secrets, and reporting

### `qaai-config`

Responsibilities:

- load runtime settings from environment variables
- centralize app/environment parsing

### `qaai-domain`

Responsibilities:

- shared contracts for projects and test runs
- stable types that can be reused by the future runner and UI

## Planned next components

### `runner`

A separate service for browser execution that will:

- receive a normalized test-run payload
- restore auth/session state
- run deterministic Playwright flows
- collect artifacts
- emit step-level results and final status back to the API

### `web`

An operator UI for:

- onboarding environments
- reviewing queued and finished runs
- inspecting failures and artifacts
- understanding release readiness

## Persistence direction

The first persistent model should include:

- projects
- environments
- roles
- secret references, not raw credentials
- test runs
- test artifacts
- run events

Postgres is the system of record. Redis will handle near-term queueing and short-lived coordination.
