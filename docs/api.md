# API Conventions

## Errors
All error responses are JSON:
```
{
  "error": "unauthorized",
  "message": "invalid api key"
}
```

## Pagination & filtering
When list endpoints are added, they will use:
- `limit` (default 50, max 200)
- `cursor` (opaque pagination token)
- optional filters via query params

This keeps pagination stable even when data changes.
