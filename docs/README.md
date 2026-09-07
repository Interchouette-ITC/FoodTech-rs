# FoodTech-rs

<p align="center">
  <strong>Equipment marketplace API with Angular shop and admin.</strong>
</p>

<p align="center">
  <a href="https://github.com/Interchouette-ITC/FoodTech-rs/actions/workflows/ci.yml"><img src="https://github.com/Interchouette-ITC/FoodTech-rs/actions/workflows/ci.yml/badge.svg?branch=dev" alt="CI" /></a>
</p>

FoodTech-rs lists and manages industrial food equipment: public catalog with
filters, authenticated listing CRUD, contact requests, and an admin area for
lookups and users. The HTTP product kernel runs on
[**Serenade**](https://github.com/Interchouette-ITC/Serenade)
([docs](https://github.com/Interchouette-ITC/Serenade/tree/dev/docs-dev)).

Canonical repo: [Interchouette-ITC/FoodTech-rs](https://github.com/Interchouette-ITC/FoodTech-rs).

Inspired by the equipment marketplace originally built as
[Pavelito113/FoodTech](https://github.com/Pavelito113/FoodTech) (ASP.NET).

**Status today:** Serenade kernel boot + Actix listen with `GET /healthz`,
Postgres schema/migrations, catalog seed, bearer auth, and public catalog HTTP
(`GET /v1/equipment`, `GET /v1/equipment/{key}`, `GET /v1/lookups`,
`POST /v1/contact-requests`, `GET /openapi.json`). Angular apps are not
scaffolded yet.

## What you get today

| Piece | Role |
| --- | --- |
| [Serenade](https://github.com/Interchouette-ITC/Serenade) | Kernel, bundles, DI, Actix listen (`serenade-http-actix`) |
| `foodtech` | Product bundle + `boot_kernel` |
| `foodtech-domain` | Pure domain placeholder |
| `foodtech-persist` | `SQLx` migrations, seeds, auth sessions |
| `foodtech-api` | HTTP binary: Serenade listen, auth, public catalog, OpenAPI |
| Docs | Product hub, contributing, security |

## Quick start

```bash
git clone https://github.com/Interchouette-ITC/FoodTech-rs.git
cd FoodTech-rs
make ci
make run-api
# GET http://127.0.0.1:8080/healthz
```

Serenade packages: [`../config/packages/`](../config/packages/). Framework overview:
[Serenade README](https://github.com/Interchouette-ITC/Serenade#readme).

## Docs

| Doc | Topic |
| --- | --- |
| [`architecture.md`](architecture.md) | Layout and Serenade request path |
| [`CONTRIBUTING.md`](CONTRIBUTING.md) | Lint bar, Make targets, PR habits |
| [`pull_request_template.md`](pull_request_template.md) | PR Summary + Test plan template |
| [`CODE_OF_CONDUCT.md`](CODE_OF_CONDUCT.md) | Community standards |
| [`SECURITY.md`](SECURITY.md) | Vulnerability reporting |
| [`../docs-dev/README.md`](../docs-dev/README.md) | Developer docs index |
| [`api-rust/`](api-rust/) | rustdoc after `make doc` |

## Layout

```text
crates/foodtech/           Serenade application kernel
crates/foodtech-domain/    domain types
crates/foodtech-persist/   SQLx + migrations
crates/foodtech-api/       HTTP API (Serenade listen)
config/packages/           Serenade package config
db/seeds/                  idempotent SQL seeds
openapi/                   committed OpenAPI dump
shops/angular/             public shop (Angular CSR)
admin/angular/             admin back-office (Angular CSR)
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
