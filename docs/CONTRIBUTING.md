# Contributing to FoodTech-rs

## Code changes

- Prefer one concern per PR.
- Run `make lint`, `make test`, and `make doc` before push (or `make ci`).
- Conventional commits: `feat: …`, `fix: …`, `docs: …`, `ci: …`, etc.
- PR body follows [`pull_request_template.md`](pull_request_template.md) (**Summary** + **Test plan** only).
- Follow the [`CODE_OF_CONDUCT.md`](CODE_OF_CONDUCT.md) and [`SECURITY.md`](SECURITY.md).

## Local gates

| Target | Action |
| --- | --- |
| `make fmt` | `cargo fmt --check` |
| `make lint` | fmt check + clippy (pedantic / nursery deny) |
| `make test` | Workspace tests |
| `make coverage` | `cargo llvm-cov` → `coverage/lcov.info` |
| `make audit` | `cargo audit` |
| `make deny` | `cargo deny check` |
| `make doc` | rustdoc → `docs/api-rust/` |
| `make ci` | `lint` + `test` + `doc` |

Extra operator notes: [`../docs-dev/DEVELOPMENT.md`](../docs-dev/DEVELOPMENT.md).

## Questions

Open a GitHub issue on [Interchouette-ITC/FoodTech-rs](https://github.com/Interchouette-ITC/FoodTech-rs).
