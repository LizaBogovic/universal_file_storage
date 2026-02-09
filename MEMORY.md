# Memory Bank

Purpose: persistent notes for the agent. Keep short, factual, and updated.

## Decisions
- Framework: `axum` + `tokio`.
- Storage: local filesystem on Ubuntu server.
- Registration: email + password (simplest implementation, no email provider required).
- File size limit: 100 MB.
- File visibility: per‑upload choice (private or public).

## Progress
- 2026-01-29: Created `PLAN.md`, `MEMORY.md`, and initial `README.md`.
- 2026-01-29: Recorded key decisions (framework, storage, auth flow).
- 2026-01-29: Updated decisions for size limit and public/private access.
- 2026-01-29: Added axum scaffold, config, tracing, and health route.
- 2026-01-29: Added Postgres DB module and initial migrations.
- 2026-01-29: Added DB-backed integration tests and docker-compose for Postgres.
- 2026-01-29: Added auth endpoints (register/login/keys) with hashing and API key auth.
- 2026-01-29: Added integration tests for auth flows.
- 2026-01-29: Added upload/download/delete endpoints with local filesystem storage and tests.
- 2026-01-29: Added multipart upload support and public download route.
- 2026-01-29: Added request flow documentation (`flow.md`).
- 2026-01-29: Added OpenAPI spec, API conventions doc, and audit logging.
- 2026-01-29: Added checksum metadata, storage trait, and security tests.
- 2026-01-29: Added unit tests for auth and audit helpers.
- 2026-01-29: Added OpenAPI contract tests and Prometheus metrics with request IDs.
- 2026-01-29: Added Dockerfile and app+db docker-compose setup.
- 2026-01-29: Added file listing, metadata endpoint, and validators.

## Open Questions
- Should public access be signed (expiring) or static public URL?

## Risks
- (empty)
