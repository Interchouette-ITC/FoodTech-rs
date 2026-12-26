# FoodTech-rs

Industrial food-equipment marketplace: **catalog shop**, **manufacturer account**, and **admin back-office**.

Same product idea as [Pavelito113/FoodTech](https://github.com/Pavelito113/FoodTech) (ASP.NET), rebuilt here as:

| Piece | What it is                             |
| ----- | -------------------------------------- |
| API   | Rust HTTP server (Postgres)            |
| Shop  | Angular site people browse and sell on |
| Admin | Angular back-office for staff          |

<p align="center">
  <a href="https://github.com/Interchouette-ITC/FoodTech-rs/actions/workflows/ci.yml"><img src="https://github.com/Interchouette-ITC/FoodTech-rs/actions/workflows/ci.yml/badge.svg?branch=dev" alt="CI" /></a>
</p>

## Run the shop on your machine (simple path)

You need three terminals (or three tabs). Do the steps **in order**.

### What to install first

1. **Git**
2. **Docker** (for Postgres)
3. **Rust** stable (`rustup` → default toolchain `stable`)
4. **Node.js** 22+ and **npm** (for the Angular shop)

### 1. Get the code

```bash
git clone https://github.com/Interchouette-ITC/FoodTech-rs.git
cd FoodTech-rs
cp .env.example .env
```

### 2. Start the database (once)

```bash
make db-up
make db-seed
```

That starts Postgres on port **5433**, creates tables, and loads demo catalog + an admin user.

### 3. Start the API (leave this running)

```bash
make run-api
```

When it is ready you can open: [http://127.0.0.1:8080/healthz](http://127.0.0.1:8080/healthz)

### 4. Start the shop UI (second terminal)

```bash
cd shops/angular
npm install
npm start
```

Or from the repo root:

```bash
make shop-angular
```

(first time: run `npm install` inside `shops/angular` if `make shop-angular` fails)

Open the shop: **[http://127.0.0.1:4242/](http://127.0.0.1:4242/)**

The shop talks to the API through a local proxy (`/api` → port 8080). You do not configure that by hand for the default setup.

## Admin user setup

Set `ADMIN_EMAIL` and `ADMIN_PASSWORD` in the environment before running `make db-seed` to create an initial admin/staff account. No default admin password is shipped.

For production Docker builds, pass the non-default admin base path via `--build-arg ADMIN_BASE_PATH=<segment>` (configured in `.env`).

Register a normal user from the shop **Registration** page if you want a manufacturer-style account.

## Optional: admin back-office

API must already be running (`make run-api`).

```bash
cd admin/angular
npm install
npm start
```

Or: `make admin-angular`

Open: **[http://127.0.0.1:4243/](http://127.0.0.1:4243/)**
Log in with the admin user above.

## Ports cheat sheet

| Service            | URL                                         |
| ------------------ | ------------------------------------------- |
| Shop (public site) | http://127.0.0.1:4242/                      |
| Admin              | http://127.0.0.1:4243/                      |
| API health         | http://127.0.0.1:8080/healthz               |
| OpenAPI JSON       | http://127.0.0.1:8080/openapi.json          |
| Postgres (Docker)  | `127.0.0.1:5433` (user/pass/db: `foodtech`) |

## Something broke?

| Symptom                               | Check                                                                             |
| ------------------------------------- | --------------------------------------------------------------------------------- |
| Shop loads but catalog empty / errors | Is `make run-api` still running? Did you run `make db-seed`?                      |
| API fails on start                    | Is Docker up? `make db-up` then `make db-seed` again                              |
| Port already in use                   | Stop the other process on 8080 / 4242 / 5433, or change `FOODTECH_BIND` in `.env` |
| `npm` / Node errors                   | Use Node 22+ (see `shops/angular/package.json` `engines`)                         |

Stop the database when you are done:

```bash
make db-down
```

## More docs

- Product overview: [`docs/README.md`](docs/README.md)
- Contributing: [`docs/CONTRIBUTING.md`](docs/CONTRIBUTING.md)
- Deeper local notes: [`docs-dev/DEVELOPMENT.md`](docs-dev/DEVELOPMENT.md)
- Shop app notes: [`shops/angular/README.md`](shops/angular/README.md)
- Admin app notes: [`admin/angular/README.md`](admin/angular/README.md)

API framework: [Serenade](https://github.com/Interchouette-ITC/Serenade).
