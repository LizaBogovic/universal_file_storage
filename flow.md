# Request Flows

This document describes the high‑level request flows and action sequence when interacting with the server.

## 1) Registration (email + password)
1. Client → `POST /v1/auth/register` with JSON `{ email, password }`.
2. Server validates input and hashes password (argon2).
3. Server inserts user into `users` (conflict if email exists).
4. Server generates API key, stores only hash in `api_keys`.
5. Server returns `{ user_id, api_key }` (API key shown once).

## 2) Login (new API key)
1. Client → `POST /v1/auth/login` with JSON `{ email, password }`.
2. Server loads user by email.
3. Server verifies password hash.
4. Server generates API key, stores hash in `api_keys`.
5. Server returns `{ user_id, api_key }`.

## 3) Create additional API key
1. Client → `POST /v1/keys` with header `X-API-Key`.
2. Server validates API key (hash lookup + revoked check).
3. Server generates new API key for user.
4. Server returns `{ api_key }`.

## 4) Upload file (private/public)
1. Client → `POST /v1/files` with header `X-API-Key` and multipart fields:
   - `file` (binary)
   - `visibility` = `public|private`
2. Server validates API key.
3. Server streams multipart to disk with size limit (100 MB).
4. Server inserts metadata into `files` with `is_public`.
5. Server returns metadata + `public_url` if public.

## 5) Download private file
1. Client → `GET /v1/files/{id}` with header `X-API-Key`.
2. Server validates API key.
3. Server loads file metadata and checks ownership.
4. Server streams file from disk with stored MIME.

## 6) Download public file
1. Client → `GET /public/{id}` (no auth).
2. Server checks file exists and is public.
3. Server streams file from disk with stored MIME.

## 7) Delete file (soft delete)
1. Client → `DELETE /v1/files/{id}` with header `X-API-Key`.
2. Server validates API key.
3. Server checks ownership and marks `deleted_at`.
4. Server returns `204 No Content`.

## 8) Health check
1. Client → `GET /health`.
2. Server returns `{ status: "ok" }`.
