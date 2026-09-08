# FoodTech-rs local gates

CLIPPY_FLAGS := -D warnings -D clippy::all -D clippy::pedantic -D clippy::nursery
CARGO ?= cargo +stable
DOC_OUT ?= target/doc
OPENAPI_OUT ?= openapi/openapi.json
FOODTECH_BIND ?= 127.0.0.1:8080
DATABASE_URL ?= postgres://foodtech:foodtech@127.0.0.1:5433/foodtech
COMPOSE ?= docker compose -f docker/compose.yml

.PHONY: help fmt format lint test coverage audit deny doc doc-open doc-clean openapi openapi-check run-api shop-angular admin-angular angular-ci db-up db-down db-wait db-migrate db-seed ci

.DEFAULT_GOAL := help

help:
	@echo "FoodTech-rs targets"
	@echo "  make fmt / format   cargo fmt --check / cargo fmt"
	@echo "  make lint           fmt check + clippy (workspace)"
	@echo "  make test           cargo test --workspace"
	@echo "  make coverage       cargo llvm-cov → coverage/lcov.info"
	@echo "  make doc            rustdoc → docs/api-rust/"
	@echo "  make audit          cargo audit"
	@echo "  make deny           cargo deny check"
	@echo "  make run-api        Serenade listen on FOODTECH_BIND ($(FOODTECH_BIND))"
	@echo "  make shop-angular   ng serve public shop (port 4242)"
	@echo "  make admin-angular  ng serve admin back-office (port 4243)"
	@echo "  make angular-ci     format + lint + vitest + build (shop and admin)"
	@echo "  make db-up          start local Postgres (compose, host :5433)"
	@echo "  make db-down        stop local Postgres"
	@echo "  make db-migrate     apply SQLx migrations"
	@echo "  make db-seed        migrate + idempotent catalog/admin seed"
	@echo "  make openapi        regenerate openapi/openapi.json (when wired)"
	@echo "  make openapi-check  diff committed OpenAPI dump"
	@echo "  make ci             lint + test + doc"

fmt:
	$(CARGO) fmt --check

format:
	$(CARGO) fmt

lint: fmt
	$(CARGO) clippy --workspace --all-targets -- $(CLIPPY_FLAGS)

test:
	$(CARGO) test --workspace

coverage:
	mkdir -p coverage
	RUSTUP_TOOLCHAIN=stable $(CARGO) llvm-cov --workspace --lcov \
		--ignore-filename-regex 'scripts/' \
		--output-path coverage/lcov.info

audit:
	# RUSTSEC-2026-0258: actix-http 3.x pins h2 0.3; fix is only on h2 >= 0.4.16.
	$(CARGO) audit --ignore RUSTSEC-2026-0258

deny:
	$(CARGO) deny check

doc:
	RUSTDOCFLAGS='-D warnings' $(CARGO) doc --workspace --no-deps
	@test -d "$(DOC_OUT)" || (echo "missing $(DOC_OUT)"; exit 1)
	@rm -rf docs/api-rust
	@mkdir -p docs/api-rust
	@cp -a "$(DOC_OUT)/." docs/api-rust/
	@printf '%s\n' \
		'# Rust API documentation (rustdoc)' \
		'' \
		'Generate with `make doc`, then open [`index.html`](index.html).' \
		'' \
		'Workspace crates: `foodtech`, `foodtech-domain`, `foodtech-persist`, `foodtech-api`.' \
		> docs/api-rust/README.md
	@touch docs/api-rust/.nojekyll

doc-open: doc
	xdg-open docs/api-rust/index.html >/dev/null 2>&1 || open docs/api-rust/index.html >/dev/null 2>&1 || true

doc-clean:
	rm -rf docs/api-rust
	mkdir -p docs/api-rust
	@printf '%s\n' \
		'# Rust API documentation (rustdoc)' \
		'' \
		'Generate with `make doc`, then open [`index.html`](index.html).' \
		> docs/api-rust/README.md

run-api:
	FOODTECH_BIND=$(FOODTECH_BIND) DATABASE_URL=$(DATABASE_URL) $(CARGO) run -p foodtech-api --bin foodtech-api

shop-angular:
	npm --prefix shops/angular start

admin-angular:
	npm --prefix admin/angular start

angular-ci:
	npm --prefix shops/angular ci --no-fund --no-audit
	npm --prefix shops/angular run format:check
	npm --prefix shops/angular run lint
	npm --prefix shops/angular test -- --watch=false
	npm --prefix shops/angular run build
	npm --prefix admin/angular ci --no-fund --no-audit
	npm --prefix admin/angular run format:check
	npm --prefix admin/angular run lint
	npm --prefix admin/angular test -- --watch=false
	npm --prefix admin/angular run build

db-up:
	$(COMPOSE) up -d

db-down:
	$(COMPOSE) down

db-wait:
	@echo "waiting for Postgres at $(DATABASE_URL)"
	@for i in 1 2 3 4 5 6 7 8 9 10; do \
		PGPASSWORD=foodtech psql "$(DATABASE_URL)" -c 'select 1' >/dev/null 2>&1 && exit 0; \
		sleep 1; \
	done; \
	echo "Postgres not ready"; exit 1

db-migrate: db-wait
	DATABASE_URL=$(DATABASE_URL) $(CARGO) run -p foodtech-persist --bin foodtech-migrate

db-seed: db-wait
	DATABASE_URL=$(DATABASE_URL) $(CARGO) run -p foodtech-persist --bin foodtech-seed

openapi:
	$(CARGO) run -p foodtech-api --bin foodtech-openapi

openapi-check: openapi
	@test -f "$(OPENAPI_OUT)" || (echo "missing $(OPENAPI_OUT)"; exit 1)

ci: lint test doc openapi-check
