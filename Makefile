.PHONY: all build release-pgo check test parity fmt docker-build docker-run docker-stop docker-redeploy audit-site real-diff oracle oracle-up oracle-down help fetch-upstream profile-smoke

CARGO ?= cargo
UPSTREAM_TESTS ?= $(firstword $(wildcard $(VNU_UPSTREAM_TESTS) ../validator-upstream/tests ../../validator-upstream/tests ./validator-upstream/tests))
DOCKER_IMAGE ?= vnu-rs:latest
DOCKER_PORT ?= 8889
# eco | balanced | max: the server's resource profile in docker-run (README).
DOCKER_PROFILE ?= balanced
# PGO=0 make docker-build: plain release build, about half the build time.
PGO ?= 1
# The long-running local server that docker-redeploy rebuilds and restarts.
VALIDATOR_NAME ?= validator
VALIDATOR_PORT ?= 8888

all: check test

help:
	@echo "vnu-rs Development & Testing Commands:"
	@echo "  make build          - Build vnu-rs release binary"
	@echo "  make release-pgo    - Build the release binary with PGO (scripts/release-pgo.sh)"
	@echo "  make test           - Run internal unit & integration tests"
	@echo "  make parity         - Run 100% upstream W3C test suite (5,824 tests)"
	@echo "  make fetch-upstream - Fetch official W3C test fixtures from upstream"
	@echo "  make check          - Type check all crates"
	@echo "  make fmt            - Format codebase with rustfmt"
	@echo "  make docker-build   - Build minimal Debian release Docker image"
	@echo "  make docker-run     - Run vnu-rs daemon in Docker (:$(DOCKER_PORT)->8888, DOCKER_PROFILE=$(DOCKER_PROFILE))"
	@echo "  make docker-stop    - Stop and remove vnu-rs Docker container"
	@echo "  make docker-redeploy - Rebuild the image and restart the $(VALIDATOR_NAME) container (:$(VALIDATOR_PORT))"
	@echo "  make profile-smoke  - Answers and RSS of server settings in temp containers (eco, balanced, max)"
	@echo "  make oracle         - Diff vnu-rs vs Java vnu on the corpus (make oracle-up first; :8899)"
	@echo "  make audit-site     - Crawl and compare production pages against Java & Rust"
	@echo "  make real-diff      - Validate stored real pages with Java & Rust, store diff in Postgres, write report"

build:
	$(CARGO) build --release

# Extra training dirs (e.g. real pages): PGO_TRAIN_DIRS="dir1 dir2" make release-pgo
release-pgo:
	CARGO=$(CARGO) VNU_UPSTREAM_TESTS=$(UPSTREAM_TESTS) ./scripts/release-pgo.sh

check:
	$(CARGO) check --workspace

test:
	$(CARGO) test --workspace

fetch-upstream:
	@if [ -d "../validator-upstream" ]; then \
		echo "Upstream directory ../validator-upstream already exists."; \
	else \
		echo "Fetching official W3C upstream test suite..."; \
		git clone --depth 1 https://github.com/validator/validator.git ../validator-upstream; \
		echo "Upstream tests ready at ../validator-upstream/tests"; \
	fi

parity:
	@if [ -z "$(UPSTREAM_TESTS)" ] || [ ! -d "$(UPSTREAM_TESTS)" ]; then \
		echo "Upstream W3C tests directory not found."; \
		echo "Run 'make fetch-upstream' to clone the official test suite from https://github.com/validator/validator,"; \
		echo "or set VNU_UPSTREAM_TESTS=/path/to/validator/tests"; \
		exit 1; \
	fi
	VNU_UPSTREAM_TESTS=$(UPSTREAM_TESTS) $(CARGO) run --release --bin eval_parity

fmt:
	$(CARGO) fmt --all

docker-build:
	docker build --build-arg PGO=$(PGO) -t $(DOCKER_IMAGE) .

docker-run:
	docker rm -f vnu-rs 2>/dev/null || true
	docker run -d --name vnu-rs -p 127.0.0.1:$(DOCKER_PORT):8888 -e VNU_BIND_ADDR=0.0.0.0 -e VNU_PROFILE=$(DOCKER_PROFILE) $(DOCKER_IMAGE)
	@echo "vnu-rs running at http://127.0.0.1:$(DOCKER_PORT)/?out=json"

docker-stop:
	docker rm -f vnu-rs 2>/dev/null || true

docker-redeploy: docker-build
	docker rm -f $(VALIDATOR_NAME) 2>/dev/null || true
	docker run -d --name $(VALIDATOR_NAME) --restart unless-stopped -p 127.0.0.1:$(VALIDATOR_PORT):8888 -e VNU_BIND_ADDR=0.0.0.0 -e VNU_PROFILE=$(DOCKER_PROFILE) $(DOCKER_IMAGE) --server 8888
	@sleep 2; curl -sf -o /dev/null -H 'Content-Type: text/html; charset=utf-8' --data-binary '<!doctype html><title>x</title>' 'http://127.0.0.1:$(VALIDATOR_PORT)/?out=json' && echo "$(VALIDATOR_NAME) up at http://127.0.0.1:$(VALIDATOR_PORT)/ ($(DOCKER_PROFILE))"

# The three profiles with RSS limits (MB) about 20% over the PGO image on 8 CPUs.
# Other settings replace them: SMOKE_SETTINGS='--setting "VNU_PROFILE=eco idle<=30"'.
SMOKE_SETTINGS ?= --setting "VNU_PROFILE=eco idle<=30 loaded<=65 peak<=115" \
	--setting "VNU_PROFILE=balanced idle<=52 loaded<=155 peak<=230" \
	--setting "VNU_PROFILE=max idle<=200 loaded<=200 peak<=295"
# e.g. SMOKE_ARGS='--pages DIR --count 50' make profile-smoke
profile-smoke:
	python3 ./scripts/profile_smoke.py --image $(DOCKER_IMAGE) $(SMOKE_SETTINGS) $(SMOKE_ARGS)

oracle-up:
	docker run -d --rm --name vnu-java-oracle -p 127.0.0.1:8899:8888 -e JAVA_TOOL_OPTIONS="-Dnu.validator.datatype.warn=true -XX:-OmitStackTraceInFastThrow" ghcr.io/validator/validator:latest

oracle-down:
	docker stop vnu-java-oracle

oracle:
	$(CARGO) run --release -p vnu-oracle --bin oracle_diff

audit-site:
	@SITEMAP_URL="$(SITEMAP)" python3 ./scripts/audit_site.py

real-diff:
	cd scripts/real_diff && uv run -q --with 'psycopg[binary]' python run.py && uv run -q --with 'psycopg[binary]' python report.py
