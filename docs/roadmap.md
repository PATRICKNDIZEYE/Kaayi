# Roadmap

## Phase 0: foundation

Current milestone.

- Rust workspace
- API skeleton
- shared domain contracts
- environment-driven configuration
- local infra bootstrap

## Phase 1: durable control plane

- add Postgres migrations
- persist projects and test runs
- define environment and role models
- define secret reference model
- add idempotent run creation

## Phase 2: execution contracts

- define runner payloads
- add queued to running to completed state transitions
- emit run events and step events
- reserve artifact locations for screenshots, traces, and video

## Phase 3: browser runner

- scaffold a Playwright-based worker
- consume queued runs
- run smoke and UAT flows against a seeded demo app
- push structured results back into the API

## Phase 4: operator UX

- build a simple onboarding console
- create run-history and failure-review views
- add release summary and recommendation surfaces
