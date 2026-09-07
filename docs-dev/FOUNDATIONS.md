# Foundations

Intended wiring for FoodTech-rs (not all of this is compiled yet).

## Serenade

Workspace will depend on public Serenade crates from
`https://github.com/Interchouette-ITC/Serenade` branch `dev`:

- `serenade-kernel`, `serenade-bundle`, `serenade-config`, `serenade-di`
- `serenade-http`, `serenade-http-actix`
- `serenade-security` (bearer firewall + app authenticator)

Package config lives under `config/packages/` (`framework.toml`, `foodtech.toml`).

## Persistence

- Postgres + SQLx embedded migrations in `foodtech-persist`
- Idempotent seeds in `db/seeds/`

## HTTP

- `foodtech-api` binds `127.0.0.1:8080` by default (`FOODTECH_BIND`)
- OpenAPI via utoipa; committed dump `openapi/openapi.json`; `make openapi-check`

## UI

- `shops/leptos-rangular` (standalone package, Trunk)
- Templates under `templates/`
- rangular from `https://github.com/Interchouette-ITC/rangular` branch `dev`
