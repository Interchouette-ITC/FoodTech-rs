# Foundations

Wiring for FoodTech-rs on [Serenade](https://github.com/Interchouette-ITC/Serenade).

## Serenade

Workspace depends on public Serenade crates from
`https://github.com/Interchouette-ITC/Serenade` branch `dev`:

- `serenade-kernel`, `serenade-bundle`, `serenade-config`, `serenade-di`
- `serenade-http`, `serenade-http-actix`
- `serenade-security` (bearer firewall + app authenticator; next)

Package config lives under `config/packages/` (`framework.toml`, `foodtech.toml`).

See also: [KERNEL.md](https://github.com/Interchouette-ITC/Serenade/blob/dev/docs-dev/KERNEL.md),
[RECIPES.md](https://github.com/Interchouette-ITC/Serenade/blob/dev/docs-dev/RECIPES.md).

## Persistence

- Postgres + SQLx embedded migrations in `foodtech-persist` (`migrations/001_init.sql`)
- Idempotent seeds in `db/seeds/catalog.sql` plus admin user via `foodtech-seed`
- Local compose: host port **5433** (`make db-up`)

## HTTP

- `foodtech-api` binds `127.0.0.1:8080` by default (`FOODTECH_BIND`)
- Today: `GET /healthz` via Serenade listen
- OpenAPI via utoipa later; committed dump `openapi/openapi.json`

## UI (Angular only)

| App | Path | Role |
| --- | --- | --- |
| Shop | `shops/angular/` | Public catalog, auth, my equipment, contact |
| Admin | `admin/angular/` | Lookups, users, contact-request management |

Leptos / rangular are out of scope for now. Both Angular apps consume the same
Serenade-backed API.
