# Angular admin

Operator back-office for FoodTech-rs (not a Cargo workspace member).

## Run

```bash
# API (repo root)
make db-up db-seed
make run-api

# Admin (this directory)
npm install
npm start
# http://127.0.0.1:4243
```

Staff login uses an admin account created via `ADMIN_EMAIL` and `ADMIN_PASSWORD` when seeding. Roles accepted:
`Admin`, `Moderator`, `Manager`.

Dev proxy: `/api/*` → API root (`FOODTECH_BIND`, default `127.0.0.1:8080`).

## Quality gates

```bash
npm run format:check
npm run lint
npm test -- --watch=false
npm run build
```

Or from the repo root: `make angular-ci`.

## Screens

- Industries / categories / manufacturers CRUD
- Users: roles + manufacturer assignment
- Contact requests: status patch

Public shop: [`../../shops/angular`](../../shops/angular).

Framework: [Serenade](https://github.com/Interchouette-ITC/Serenade).
