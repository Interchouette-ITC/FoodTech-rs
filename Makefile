# FoodTech-rs local gates

CLIPPY_FLAGS := -D warnings -D clippy::all -D clippy::pedantic -D clippy::nursery
CARGO ?= cargo +stable
DOC_OUT ?= target/doc
OPENAPI_OUT ?= openapi/openapi.json
FOODTECH_BIND ?= 127.0.0.1:8080

.PHONY: help fmt format lint test coverage audit deny doc doc-open doc-clean openapi openapi-check run-api ci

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
	$(CARGO) audit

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
	FOODTECH_BIND=$(FOODTECH_BIND) $(CARGO) run -p foodtech-api

openapi:
	@echo "OpenAPI generator not wired yet; placeholder at $(OPENAPI_OUT)"

openapi-check:
	@test -f "$(OPENAPI_OUT)" || (echo "missing $(OPENAPI_OUT)"; exit 1)
	@echo "openapi-check: placeholder present"

ci: lint test doc
