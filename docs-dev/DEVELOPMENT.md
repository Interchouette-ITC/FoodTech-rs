# Development

## Layout

See [`../docs/architecture.md`](../docs/architecture.md).

## Local gates

From the repo root:

```bash
make format   # apply rustfmt
make lint     # fmt check + clippy deny set
make test
make ci       # lint + test + doc
```

Unset any `CARGO_TARGET_DIR` that points at a Cursor sandbox cache before
building.

## Credentials

```bash
ln -sfn ../.github .github_credentials
```

Gitignored. Used by `gh` / GitHub MCP. Never commit.

## Reference C# tree

`FoodTech_ref/` is a local clone of the upstream C# app for behavior parity.
It is gitignored and must not be pushed.

## Database (when wired)

Default DSN (see `.env.example`):

```text
postgres://foodtech:foodtech@127.0.0.1:5432/foodtech
```

```bash
docker compose -f docker/compose.yml up -d
```

## UI shops (when wired)

```bash
# API on :8080 (make run-api)
# Angular shop: shops/angular (ng serve + proxy)
# Leptos shop: shops/leptos (Trunk + /api proxy)
```

Framework: [Serenade](https://github.com/Interchouette-ITC/Serenade).
