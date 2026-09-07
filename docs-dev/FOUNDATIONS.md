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

- Postgres + SQLx embedded migrations in `foodtech-persist`
- Idempotent seeds in `db/seeds/`

## HTTP

- `foodtech-api` binds `127.0.0.1:8080` by default (`FOODTECH_BIND`)
- Today: `GET /healthz` via Serenade listen
- OpenAPI via utoipa later; committed dump `openapi/openapi.json`

## UI tracks

| Track | Path | Notes |
| --- | --- | --- |
| Angular | `shops/angular/` | CSR shop + admin screens (scaffold next) |
| Leptos | `shops/leptos/` | CSR shop (Trunk); **not** rangular |

Both consume the same Serenade-backed API.
