# Architecture

## Today

The workspace is a **bed**: four crates compile and `make ci` runs. There is no
HTTP listen, database schema, or browser UI yet.

```text
foodtech-api (bin)
  └─ foodtech (kernel placeholder)
       ├─ foodtech-domain
       └─ foodtech-persist
```

## Intended path (not shipped)

```text
Browser (Leptos CSR + rangular)
  │  Trunk proxy /api → API
  ▼
foodtech-api (Actix + Serenade AsyncHttpKernel)
  │  bearer auth (serenade-security + app user store)
  ▼
foodtech (kernel / DI / config)
  ▼
foodtech-persist (SQLx + Postgres)
  ▼
foodtech-domain (pure types)
```

Public catalog, authenticated equipment CRUD, contact requests, and admin
lookup/user APIs will sit on `/v1/…` with a committed OpenAPI dump under
`openapi/`.

## Boundaries

| Crate | May depend on |
| --- | --- |
| `foodtech-domain` | serde only |
| `foodtech-persist` | domain + SQLx |
| `foodtech` | domain, persist, Serenade |
| `foodtech-api` | foodtech + HTTP adapters |
| `shops/leptos-rangular` | rangular / Leptos only (calls HTTP) |
