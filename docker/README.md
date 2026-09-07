# Docker

`compose.yml` runs local Postgres (`foodtech` / `foodtech` on host port **5433**).

```bash
docker compose -f docker/compose.yml up -d
```

Default `DATABASE_URL` (see `.env.example`):

```text
postgres://foodtech:foodtech@127.0.0.1:5433/foodtech
```

API image packaging is not shipped yet.
