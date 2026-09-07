# Supply chain

## Local

```bash
make audit   # cargo audit
make deny    # cargo deny check
```

## CI

The `supply-chain` job runs the same targets on code changes.

## Dependabot

Weekly cargo + github-actions updates (majors ignored) via
[`.github/dependabot.yml`](../.github/dependabot.yml).
