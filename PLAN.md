# Implementation Plan (Agent Checklist)

This is the working plan the agent will follow and update with completion marks.

## 0. Project framing
- [x] Confirm scope: supported file types (text/images/audio/video/pdf), 100 MB max size, retention/quotas TBD.
- [ ] Define non‑functional goals: performance, availability, security, compliance.
- [ ] Decide deployment target: local, Docker, cloud.

## 1. Architecture & tech choices
- [x] Choose HTTP framework (`axum`) and runtime (`tokio`).
- [ ] Choose DB and migration tool (`sqlx` + `sqlx-cli` or `diesel`).
- [x] Choose storage backend: LocalFS on Ubuntu server.
- [x] Decide auth model: API key + passwordless registration.

## 2. Repository layout
- [x] Define crate/module layout (`src/`, `src/routes`, `src/config`, `src/app`, `src/error`).
- [x] Add config system (`config`/env) and typed settings.
- [x] Add error handling (`thiserror`, `anyhow`) and tracing.
- [x] Add DB module and migration runner.

## 3. Data model & migrations
- [x] Design tables: `users`, `api_keys`, `files` (visibility), `audit_log`.
- [x] Add indexes and constraints.
- [x] Write migration scripts.

## 4. API design (contract-first)
- [x] Define REST endpoints and request/response schemas.
- [x] Document with OpenAPI/Swagger (`openapi.yaml`).
- [x] Decide on pagination, filtering, and errors (`docs/api.md`).

## 5. Security & auth
- [x] Implement user registration (email + password).
- [x] Hash passwords (argon2).
- [x] Issue API keys (prefix + random secret), store hash only.
- [x] Middleware/extractor for API key auth.
- [x] Audit logging.

## 6. File pipeline
- [x] Upload: multipart + streaming + 100 MB size limit.
- [x] Download: streaming + content-type, public/private access.
- [x] Delete: soft delete.
- [x] Metadata: checksum, MIME, size, owner, timestamps.
- [ ] Optional: chunked/resumable uploads.

## 7. Storage backends
- [x] LocalFS backend.
- [x] Uniform `StorageBackend` trait.

## 8. Testing strategy
- [x] Unit tests for auth and audit helpers.
- [x] Integration tests for health + migrations (DB-backed).
- [x] Integration tests for auth flows (register/login/keys).
- [x] Contract tests for OpenAPI.
- [x] Security tests (no-key, invalid-key).

## 9. Observability & ops
- [x] Structured logging and request IDs.
- [x] Metrics (Prometheus) and health endpoints.
- [x] Dockerfile + Compose.

## 10. Documentation
- [ ] README with setup, env vars, and API examples.
- [ ] Quickstart + curl examples.
- [ ] Dev notes.

## Progress log
- [x] Initialized plan and memory bank.
