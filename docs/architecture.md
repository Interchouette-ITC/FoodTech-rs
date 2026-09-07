# Architecture

## Today

Serenade boots the product kernel; Actix serves every request through an
[`AsyncHttpKernel`](https://github.com/Interchouette-ITC/Serenade/tree/dev/crates/serenade-http):

```text
foodtech-api (bin)
  ├─ foodtech::boot_kernel   (FrameworkBundle + FoodtechBundle)
  └─ serenade_http_actix::listen → GET /healthz
       └─ foodtech / foodtech-domain / foodtech-persist
```

Framework docs: [Serenade KERNEL](https://github.com/Interchouette-ITC/Serenade/blob/dev/docs-dev/KERNEL.md),
[BUNDLES](https://github.com/Interchouette-ITC/Serenade/blob/dev/docs-dev/BUNDLES.md).

## Intended path (Angular apps not scaffolded yet)

```text
shops/angular (public)          admin/angular (back-office)
  │  proxy /api → API             │  proxy /api → API
  └───────────────┬───────────────┘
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

Shop and admin are both Angular; they share one OpenAPI `/v1/…` surface.

## Boundaries

| Crate / app | May depend on |
| --- | --- |
| `foodtech-domain` | serde only |
| `foodtech-persist` | domain + SQLx |
| `foodtech` | domain, persist, [Serenade](https://github.com/Interchouette-ITC/Serenade) |
| `foodtech-api` | foodtech + Serenade HTTP adapters |
| `shops/angular` | Angular only (calls HTTP) |
| `admin/angular` | Angular only (calls HTTP) |
