# Universal File Storage (Rust)

A modern, secure file storage service for text, images, audio, video, and PDF with an ergonomic API and API‑key based access.

## Goals
- Simple registration flow (email + password) to obtain an API key.
- Secure, professional Rust codebase with best practices and tests.
- Local filesystem storage on a dedicated Ubuntu server.
- Per‑upload visibility: private or public.

## Limits
- Max file size: 100 MB.

## Quickstart (dev)
1) Start services: `docker compose up -d --build`.
2) Server runs on `http://localhost:8080`.

For local (non-docker):
1) Start Postgres: `docker compose up -d`.
2) Configure env vars (see `.env.example`).
3) Run migrations (auto on startup).
4) Start the server.

## Tests
Integration tests use a real Postgres instance (see `docker-compose.yml`).

Example:
```
export DATABASE_URL=postgres://ufs:ufs@localhost:5432/universal_file_storage
cargo test
```

## API (high level)
- `POST /v1/auth/register` — create account.
- `POST /v1/auth/login` — login and obtain a new API key.
- `POST /v1/keys` — create additional key (requires `X-API-Key`).
- `POST /v1/files` — upload file (multipart, visibility: public/private).
- `GET /v1/files` — list files (pagination via cursor).
- `GET /v1/files/{id}` — download (private requires API key, public allowed).
- `GET /v1/files/{id}/meta` — file metadata.
- `DELETE /v1/files/{id}` — delete.
- `GET /public/{id}` — download public file (no auth).
- `GET /metrics` — Prometheus metrics.

## OpenAPI
See `openapi.yaml` for the current API specification.

## Conventions
See `docs/api.md` for errors, pagination, and filtering rules.

## Upload example
```
curl -X POST http://localhost:8080/v1/files \
  -H "x-api-key: <api_key>" \
  -F "visibility=public" \
  -F "file=@/path/to/file.txt"
```

## Registration flow (simple)
1) Client calls `/v1/auth/register` with email + password.
2) Server returns `api_key` once; client must store it.
3) All subsequent calls require `X-API-Key` header.

## Status
This repository is under active development. See `PLAN.md` for the agent’s working checklist and `MEMORY.md` for decisions/progress.
