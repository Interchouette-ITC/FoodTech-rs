# FoodTech-rs

<p align="center">
  <strong>Equipment marketplace API and UI in Rust.</strong>
</p>

<p align="center">
  <a href="https://github.com/Interchouette-ITC/FoodTech-rs/actions/workflows/ci.yml"><img src="https://github.com/Interchouette-ITC/FoodTech-rs/actions/workflows/ci.yml/badge.svg?branch=dev" alt="CI" /></a>
</p>

FoodTech-rs lists and manages industrial food equipment: public catalog with
filters, authenticated listing CRUD, contact requests, and an admin area for
lookups and users.

Canonical repo: [Interchouette-ITC/FoodTech-rs](https://github.com/Interchouette-ITC/FoodTech-rs).

**Status today:** repository bed (workspace crates, docs, CI). Serenade HTTP
listen, Postgres schema, and the Leptos/rangular shop are not shipped yet.

## What you get today

| Piece | Role |
| --- | --- |
| `foodtech-domain` | Pure domain placeholder |
| `foodtech-persist` | Persist facade placeholder (SQLx next) |
| `foodtech` | Application kernel placeholder |
| `foodtech-api` | CLI bed binary (`foodtech-api`) |
| Docs | Product hub, contributing, security |

## Quick start

```bash
git clone https://github.com/Interchouette-ITC/FoodTech-rs.git
cd FoodTech-rs
make ci
cargo run -p foodtech-api
```

## Docs

| Doc | Topic |
| --- | --- |
| [`architecture.md`](architecture.md) | Layout and intended request path |
| [`CONTRIBUTING.md`](CONTRIBUTING.md) | Lint bar, Make targets, PR habits |
| [`pull_request_template.md`](pull_request_template.md) | PR Summary + Test plan template |
| [`CODE_OF_CONDUCT.md`](CODE_OF_CONDUCT.md) | Community standards |
| [`SECURITY.md`](SECURITY.md) | Vulnerability reporting |
| [`../docs-dev/README.md`](../docs-dev/README.md) | Developer docs index |
| [`api-rust/`](api-rust/) | rustdoc after `make doc` |

## Layout

```text
crates/foodtech/           application kernel
crates/foodtech-domain/    domain types
crates/foodtech-persist/   SQLx + migrations
crates/foodtech-api/       HTTP API binary
config/packages/           Serenade-style package config
db/seeds/                  idempotent SQL seeds
openapi/                   committed OpenAPI dump
shops/leptos-rangular/     Leptos CSR + rangular UI (standalone)
templates/                 rangular panels
docker/                    local Postgres compose
docs/                      product docs (this hub)
docs-dev/                  developer notes
```

## Contributing

1. Read [`CONTRIBUTING.md`](CONTRIBUTING.md) and [`../docs-dev/DEVELOPMENT.md`](../docs-dev/DEVELOPMENT.md).
2. Prefer Make targets (`make ci`) over ad-hoc cargo lines.
3. One concern per PR. Commits and docs in **English**.

## License

**OSL-3.0**. See [`../LICENSE`](../LICENSE).
