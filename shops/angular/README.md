# Angular shop

Public CSR shop for FoodTech-rs (not a Cargo workspace member).

## Run

```bash
# API (repo root)
make db-up db-seed
make run-api

# Shop (this directory)
npm install
npm start
# http://127.0.0.1:4242
```

Dev proxy: browser `/api/*` → API root (`FOODTECH_BIND`, default `127.0.0.1:8080`).
Override with `FOODTECH_API_PROXY=http://127.0.0.1:8090`.

## Quality gates

```bash
npm run format:check
npm run lint
npm test -- --watch=false
npm run build
```

Or from the repo root: `make angular-ci`.

## What it covers

- Catalog list + industry filter + search
- Equipment detail
- Register / login / logout (bearer in `localStorage`)
- Contact request form
- My equipment (authenticated list)

Admin lives under [`../../admin/angular`](../../admin/angular).

Framework: [Serenade](https://github.com/Interchouette-ITC/Serenade).
