# Development

## Layout

See [`../docs/architecture.md`](../docs/architecture.md).

## Local gates

From the repo root:

```bash
make format   # apply rustfmt
make lint     # fmt check + clippy deny set
make test
make ci       # lint + test + doc
```

Unset any `CARGO_TARGET_DIR` that points at a Cursor sandbox cache before
building.

## Credentials

```bash
ln -sfn ../.github .github_credentials
```

Gitignored. Used by `gh` / GitHub MCP. Never commit.

## Reference C# tree

`FoodTech_ref/` is a local clone of the upstream C# app for behavior parity.
It is gitignored and must not be pushed.

## Database

Default DSN (see `.env.example`; host port **5433**):

```text
postgres://foodtech:foodtech@127.0.0.1:5433/foodtech
```

```bash
make db-up
make db-migrate
make db-seed
```

API needs `DATABASE_URL` (see `.env.example`). Auth routes:

```text
POST /v1/auth/register
POST /v1/auth/login
POST /v1/auth/logout   # Authorization: Bearer <token>
GET  /v1/auth/me       # Authorization: Bearer <token>
```

Initial admin is created on seed only when `ADMIN_EMAIL` and `ADMIN_PASSWORD` are both set.

Public catalog:

```text
GET  /v1/equipment
GET  /v1/equipment/{id|slug}
GET  /v1/lookups
POST /v1/contact-requests
GET  /openapi.json
```

Regenerate the committed OpenAPI dump with `make openapi` (validates
`openapi/openapi.json`).

Authenticated owner equipment:

```text
GET/POST    /v1/me/equipment
GET/PUT/DELETE /v1/me/equipment/{id}
POST        /v1/me/equipment/{id}/duplicate
POST        /v1/me/equipment/{id}/images
DELETE      /v1/me/equipment/{id}/images/{image_id}
```

Staff (`Admin` / `Moderator` / `Manager`):

```text
CRUD  /v1/admin/industries
CRUD  /v1/admin/equipment-categories
CRUD  /v1/admin/manufacturers
GET   /v1/admin/users, /v1/admin/users/{id}
PUT   /v1/admin/users/{id}/roles
PUT   /v1/admin/users/{id}/manufacturer
GET   /v1/admin/contact-requests
GET/PATCH /v1/admin/contact-requests/{id}
```

## UI apps (when wired)

```bash
# API on :8080 (make run-api)
# Shop:  shops/angular  (ng serve + proxy /api)
# Admin: admin/angular  (ng serve + proxy /api)
```

Framework: [Serenade](https://github.com/Interchouette-ITC/Serenade).
