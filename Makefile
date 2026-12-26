# ==========================================================
# Dev Toolbox Master Makefile — 2026
# ==========================================================

.DEFAULT_GOAL := help

SHELL := /bin/bash
.SHELLFLAGS := -eu -o pipefail -c

VERSION := $(shell cat VERSION 2>/dev/null || echo "0.0.0")
ROOT_DIR := $(CURDIR)
WORKDIR := /workspace
LOCAL_UID := $(shell id -u)
LOCAL_GID := $(shell id -g)

TOOLBOX_DIRS := $(sort $(dir $(wildcard containers/*/Dockerfile)))
TOOLBOXES := $(patsubst containers/%/,%,$(TOOLBOX_DIRS))

COMPOSE_PROFILES := --profile dev --profile monitoring --profile ci --profile dotnet
DEV_PROFILES := --profile dev --profile dotnet

REPORTS_DIR := reports
RUST_REPORTS_DIR := reports-rust

# Rust tools share one Cargo workspace and target directory under tools/.
TOOLS_DIR := tools
TOOLS_TARGET := $(TOOLS_DIR)/target
MUSL_TARGET := x86_64-unknown-linux-musl
DIST_DIR := dist

TRIAGE_DIR := $(TOOLS_DIR)/net-triage-rs
TRIAGE_BIN := $(TOOLS_TARGET)/release/net-triage
TRIAGE_PORT := $(or $(PORT),443)

DOCTOR_DIR := tools/vm-doctor-rs
DOCTOR_BIN := $(TOOLS_TARGET)/release/vm-doctor
DOCTOR_OUTDIR := $(or $(OUTDIR),$(RUST_REPORTS_DIR))
# node-exporter's textfile collector reads this directory (make up-mon).
DOCTOR_TEXTFILE := monitoring/node-exporter/textfile/vm_doctor.prom

COMMON_DOCKER_ARGS := \
	--privileged \
	--pid=host \
	-v /:/host \
	-v /var/run/docker.sock:/var/run/docker.sock \
	-v "$(ROOT_DIR)":$(WORKDIR) \
	-w $(WORKDIR)

# Rust targets run the toolbox-rust image directly rather than through
# Compose, so they do not need .env (Compose validates every service).
# They run as the calling user, so build output is not owned by root.
# The named volume caches downloaded crates between runs.
RUST_IMAGE := toolbox-rust:latest
RUST_USER := $(LOCAL_UID):$(LOCAL_GID)
RUST_RUN = docker run --rm --user $(RUST_USER) \
	-v "$(ROOT_DIR)":$(WORKDIR) -w $(WORKDIR) \
	-v toolbox-cargo-home:/cargo \
	--entrypoint bash

# ----------------------------------------------------------
# Reusable macros
# ----------------------------------------------------------

define build_toolbox
	@echo "Building toolbox-$(1)..."
	@docker build \
		-t toolbox-$(1):latest \
		-f containers/$(1)/Dockerfile \
		containers/$(1)
endef

define run_toolbox
	$(call build_toolbox,$(1))
	-@docker rm -f dev-$(1) >/dev/null 2>&1 || true
	@docker run --rm -it \
		--name dev-$(1) \
		$(COMMON_DOCKER_ARGS) \
		toolbox-$(1):latest $(2)
endef

define run_toolbox_background
	$(call build_toolbox,$(1))
	-@docker rm -f dev-$(1) >/dev/null 2>&1 || true
	@docker run -d \
		--name dev-$(1) \
		$(COMMON_DOCKER_ARGS) \
		toolbox-$(1):latest tail -f /dev/null
endef

# Build the image if it is missing or predates running as the calling user.
define ensure_rust_image
	@docker image inspect -f '{{.Config.Env}}' $(RUST_IMAGE) 2>/dev/null | grep -q 'CARGO_HOME=/cargo' || \
		$(MAKE) --no-print-directory _build-one BOX=rust
endef

define rust_cmd
	$(call ensure_rust_image)
	@$(RUST_RUN) $(RUST_IMAGE) -c 'cd $(1) && $(2)'
endef

define require_target
	@if [ -z "$(TARGET)" ]; then \
		echo "TARGET is required. Example: make $(1) TARGET=example.com"; \
		exit 1; \
	fi
endef

# ----------------------------------------------------------
# Phony declarations
# ----------------------------------------------------------

.PHONY: help version preflight demo \
	build build-toolbox update list-toolboxes \
	ubuntu debian rocky kali alpine python kubernetes monitoring-shell security oci \
	kali-up kali-shell rocky-up rocky-shell python-up python-shell \
	up-dev up-mon up-arcane up-all down rebuild ps logs monitoring-check mon-reload \
	aws-shell tf-shell dotnet-shell go-shell rust-shell rust-check tools-check tools-dist \
	check lint shellcheck yaml-lint dockerfile-lint security-scan ci-local makefile-check \
	doctor doctor-build doctor-run doctor-test doctor-clippy doctor-fmt doctor-check \
	doctor-report doctor-json doctor-history doctor-diff doctor-clean doctor-install doctor-install-timer \
	doctor-legacy-fix doctor-legacy-docker-cache \
	triage triage-build triage-run triage-test triage-clippy triage-fmt triage-check \
	triage-debug triage-json \
	clean clean-rust clean-reports clean-temp \
	prune prune-images prune-containers prune-build-cache nuke

# ----------------------------------------------------------
# Help
# ----------------------------------------------------------

help:
	@echo ""
	@echo "Dev Toolbox — SRE / Platform Control Center"
	@echo "Version: $(VERSION)"
	@echo ""
	@echo "Validation"
	@echo "  make preflight              Verify Docker and Compose"
	@echo "  make makefile-check         Validate core Make targets"
	@echo "  make check                  Show container health"
	@echo "  make ci-local               Run local CI workflow"
	@echo ""
	@echo "VM Doctor"
	@echo "  make doctor                 Build and run VM Doctor"
	@echo "  make doctor-build           Build release binary"
	@echo "  make doctor-run             Run existing binary"
	@echo "  make doctor-test            Run tests"
	@echo "  make doctor-clippy          Run Clippy with warnings denied"
	@echo "  make doctor-fmt             Format and verify formatting"
	@echo "  make doctor-check           Run fmt, Clippy, tests, and release build"
	@echo "  make doctor-report          Open newest text report"
	@echo "  make doctor-json            Print newest JSON report"
	@echo "  make doctor-history         List recent reports"
	@echo "  make doctor-diff [HOST=h]   Compare the two newest reports for one host"
	@echo "  make doctor-clean           Remove generated doctor reports"
	@echo "  make doctor-install         Install binary to /usr/local/bin"
	@echo "  make doctor-install-timer   Install binary + daily systemd timer (metrics for node-exporter)"
	@echo ""
	@echo "Network Triage"
	@echo "  make triage TARGET=host     Build and run network triage"
	@echo "  make triage-json TARGET=host"
	@echo "  make triage-debug TARGET=host"
	@echo "  make triage-check           Run fmt, Clippy, tests, and release build"
	@echo ""
	@echo "Rust Tools (workspace in tools/)"
	@echo "  make tools-check            Run fmt, Clippy, and tests for every tool"
	@echo "  make tools-dist             Build static musl binaries into dist/"
	@echo ""
	@echo "Toolbox Shells"
	@echo "  make ubuntu | debian | rocky | kali | alpine"
	@echo "  make python | kubernetes | monitoring-shell | security | oci"
	@echo "  make rust-shell | go-shell | tf-shell | dotnet-shell | aws-shell"
	@echo ""
	@echo "Stacks"
	@echo "  make up-dev | up-mon | up-arcane | up-all"
	@echo "  make down | rebuild | ps | logs"
	@echo "  make monitoring-check       Validate Prometheus/Alertmanager/Alloy config + alert tests"
	@echo "  make mon-reload             Apply monitoring config/rule edits without a restart"
	@echo ""
	@echo "Maintenance"
	@echo "  make prune                  Safe Docker prune"
	@echo "  make prune-images           Remove dangling images"
	@echo "  make prune-containers       Remove stopped containers"
	@echo "  make prune-build-cache      Remove unused build cache"
	@echo "  make nuke                   Destroy stacks and volumes (confirmation required)"
	@echo ""
	@echo "  make clean                   Purge Rust builds, test reports, and temp files"
	@echo "  make clean-rust              Clean Rust dependencies and target dirs"
	@echo "  make clean-reports           Remove generated diagnostic reports"
	@echo "  make clean-temp              Purge .bak, .tmp, and empty directories"
	@echo ""

version:
	@echo "$(VERSION)"

# ----------------------------------------------------------
# Preflight / demo
# ----------------------------------------------------------

preflight:
	@echo "Running preflight checks..."
	@command -v docker >/dev/null 2>&1 || { echo "docker is not installed"; exit 1; }
	@docker info >/dev/null 2>&1 || { echo "Docker daemon is not running"; exit 1; }
	@docker compose version >/dev/null 2>&1 || { echo "Docker Compose plugin is unavailable"; exit 1; }
	@echo "Preflight checks passed"

demo: preflight
	@$(MAKE) check
	@$(MAKE) doctor || true

# ----------------------------------------------------------
# Build / update
# ----------------------------------------------------------

build:
	@echo "Building all discovered toolbox images..."
	@for box in $(TOOLBOXES); do \
		echo "Building toolbox-$$box"; \
		docker build $(BUILD_FLAGS) -t toolbox-$$box:latest -f containers/$$box/Dockerfile containers/$$box; \
	done

build-toolbox:
	@if [ -z "$(BOX)" ]; then \
		echo "BOX is required. Example: make build-toolbox BOX=rust"; \
		exit 1; \
	fi
	@$(MAKE) --no-print-directory _build-one BOX=$(BOX)

.PHONY: _build-one
_build-one:
	$(call build_toolbox,$(BOX))

# Rebuild every toolbox against freshly pulled base images (the FROM lines
# are the single source of truth) and pull the pinned Compose service images.
update:
	@echo "Rebuilding toolboxes with fresh base images..."
	@$(MAKE) --no-print-directory build BUILD_FLAGS=--pull
	@echo "Pulling pinned Compose service images..."
	@docker compose $(COMPOSE_PROFILES) pull --ignore-buildable
	@docker image prune -f

list-toolboxes:
	@echo "Discovered toolboxes:"
	@for box in $(TOOLBOXES); do echo "  - $$box"; done

# ----------------------------------------------------------
# Ephemeral shells
# ----------------------------------------------------------

ubuntu:
	$(call run_toolbox,ubuntu,)

debian:
	$(call run_toolbox,debian,)

rocky:
	$(call run_toolbox,rocky,)

kali:
	$(call run_toolbox,kali,/bin/bash)

alpine:
	$(call run_toolbox,alpine,)

python:
	$(call build_toolbox,python)
	-@docker rm -f dev-python >/dev/null 2>&1 || true
	@docker run --rm -it \
		--name dev-python \
		$(COMMON_DOCKER_ARGS) \
		-v "$${HOME}/.aws:/root/.aws:ro" \
		toolbox-python:latest /bin/bash

kubernetes:
	$(call run_toolbox,kubernetes,)

monitoring-shell:
	$(call run_toolbox,monitoring,)

security:
	$(call run_toolbox,security,)

oci:
	$(call run_toolbox,oci,)

# ----------------------------------------------------------
# Background shells
# ----------------------------------------------------------

kali-up:
	$(call run_toolbox_background,kali)

kali-shell:
	@docker exec -it dev-kali bash || { echo "dev-kali is not running. Use: make kali-up"; exit 1; }

rocky-up:
	$(call run_toolbox_background,rocky)

rocky-shell:
	@docker exec -it dev-rocky bash || { echo "dev-rocky is not running. Use: make rocky-up"; exit 1; }

python-up:
	$(call build_toolbox,python)
	-@docker rm -f dev-python >/dev/null 2>&1 || true
	@docker run -d \
		--name dev-python \
		$(COMMON_DOCKER_ARGS) \
		-v "$${HOME}/.aws:/root/.aws:ro" \
		toolbox-python:latest tail -f /dev/null

python-shell:
	@docker exec -it dev-python bash || { echo "dev-python is not running. Use: make python-up"; exit 1; }

# ----------------------------------------------------------
# Compose stacks
# ----------------------------------------------------------

# Create the emulator's shared directory first, or Docker makes it root-owned.
.PHONY: _aws-emulator-dir
_aws-emulator-dir:
	@mkdir -p "$${HOME}/.aws/emulator"

up-dev: _aws-emulator-dir
	@docker compose $(DEV_PROFILES) up -d

up-mon:
	@docker compose --profile monitoring up -d

up-arcane:
	@docker compose $(DEV_PROFILES) up -d arcane

up-all: _aws-emulator-dir
	@docker compose $(COMPOSE_PROFILES) up -d

down:
	@docker compose $(COMPOSE_PROFILES) down --remove-orphans

rebuild: nuke _aws-emulator-dir
	@docker compose $(COMPOSE_PROFILES) up -d --build

ps:
	@docker compose $(COMPOSE_PROFILES) ps

logs:
	@docker compose $(COMPOSE_PROFILES) logs --tail=100 -f

# Validate with the same pinned images the stack runs (read from compose).
PROM_IMAGE = $(shell sed -n 's/^ *image: \(prom\/prometheus:.*\)/\1/p' docker-compose.yml)
AM_IMAGE = $(shell sed -n 's/^ *image: \(prom\/alertmanager:.*\)/\1/p' docker-compose.yml)
LOKI_IMAGE = $(shell sed -n 's/^ *image: \(grafana\/loki:.*\)/\1/p' docker-compose.yml)
ALLOY_IMAGE = $(shell sed -n 's/^ *image: \(grafana\/alloy:.*\)/\1/p' docker-compose.yml)
PROM_RULE_FILES = $(patsubst monitoring/prometheus/%,/etc/prometheus/%,$(wildcard monitoring/prometheus/rules/*.yml))

monitoring-check:
	@echo "Prometheus config and rules ($(PROM_IMAGE))"
	@docker run --rm -v "$(ROOT_DIR)/monitoring/prometheus:/etc/prometheus:ro" --entrypoint promtool \
		$(PROM_IMAGE) check config --syntax-only /etc/prometheus/prometheus.yml
	@docker run --rm -v "$(ROOT_DIR)/monitoring/prometheus:/etc/prometheus:ro" --entrypoint promtool \
		$(PROM_IMAGE) check rules $(PROM_RULE_FILES)
	@echo "Alert rule unit tests"
	@docker run --rm -v "$(ROOT_DIR)/monitoring/prometheus:/etc/prometheus:ro" -w /etc/prometheus/tests \
		--entrypoint promtool $(PROM_IMAGE) test rules rules_test.yml
	@echo "Alertmanager config ($(AM_IMAGE))"
	@docker run --rm -v "$(ROOT_DIR)/monitoring/alertmanager:/etc/alertmanager:ro" --entrypoint amtool \
		$(AM_IMAGE) check-config /etc/alertmanager/alertmanager.yml
	@echo "Loki config ($(LOKI_IMAGE))"
	@docker run --rm -v "$(ROOT_DIR)/monitoring/loki:/etc/loki:ro" \
		$(LOKI_IMAGE) -config.file=/etc/loki/loki.yml -verify-config
	@echo "Alloy config ($(ALLOY_IMAGE))"
	@docker run --rm -v "$(ROOT_DIR)/monitoring/alloy:/etc/alloy:ro" \
		$(ALLOY_IMAGE) fmt /etc/alloy/config.alloy >/dev/null
	@echo "Monitoring config validation passed"

mon-reload:
	@curl -fsS -X POST http://localhost:9091/-/reload && echo "Prometheus reloaded"
	@curl -fsS -X POST http://localhost:9093/-/reload && echo "Alertmanager reloaded"

# ----------------------------------------------------------
# Compose shells
# ----------------------------------------------------------

aws-shell:
	@docker exec -it dev-aws bash || { echo "dev-aws is not running. Use: make up-dev"; exit 1; }

tf-shell:
	@docker exec -it dev-terraform bash || { echo "dev-terraform is not running. Use: make up-dev"; exit 1; }

dotnet-shell:
	@docker exec -it dev-dotnet bash || { echo "dev-dotnet is not running. Use: make up-dev"; exit 1; }

go-shell:
	@docker compose --profile dev run --rm --entrypoint bash go

rust-shell:
	$(call ensure_rust_image)
	@$(RUST_RUN) -it $(RUST_IMAGE)

rust-check:
	$(call rust_cmd,.,rustc --version && cargo --version && cargo audit --version && rustup target list --installed)

# ----------------------------------------------------------
# Health / observability
# ----------------------------------------------------------

check:
	@echo "Compose service health:"
	@docker compose $(COMPOSE_PROFILES) ps
	@echo ""
	@echo "Standalone containers:"
	@for c in dev-ubuntu dev-debian dev-rocky dev-kali dev-alpine dev-python dev-kubernetes dev-monitoring dev-security dev-oci; do \
		if docker ps --format '{{.Names}}' | grep -q "^$$c$$"; then \
			echo "  RUNNING     $$c"; \
		else \
			echo "  NOT RUNNING $$c"; \
		fi; \
	done

# ----------------------------------------------------------
# VM Doctor
# ----------------------------------------------------------

doctor: doctor-build doctor-run

doctor-build:
	$(call rust_cmd,$(DOCTOR_DIR),cargo build --release)

doctor-run:
	@if [ ! -x "$(DOCTOR_BIN)" ]; then \
		echo "VM Doctor binary not found. Run: make doctor-build"; \
		exit 1; \
	fi
	@sudo ./$(DOCTOR_BIN) --outdir $(DOCTOR_OUTDIR) --textfile $(DOCTOR_TEXTFILE)

doctor-diff:
	@if [ ! -x "$(DOCTOR_BIN)" ]; then \
		echo "VM Doctor binary not found; building it first..."; \
		$(MAKE) doctor-build; \
	fi
	@$(DOCTOR_BIN) --compare --outdir "$(DOCTOR_OUTDIR)" $(if $(HOST),--host "$(HOST)")

doctor-test:
	$(call rust_cmd,$(DOCTOR_DIR),cargo test)

doctor-clippy:
	$(call rust_cmd,$(DOCTOR_DIR),cargo clippy --all-targets --all-features -- -D warnings)

doctor-fmt:
	$(call rust_cmd,$(DOCTOR_DIR),cargo fmt --all -- --check)

doctor-check: doctor-fmt doctor-clippy doctor-test doctor-build
	@echo "VM Doctor validation passed"

doctor-report:
	@if [ ! -d "$(DOCTOR_OUTDIR)" ]; then \
		echo "No report directory found. Run: make doctor"; \
		exit 1; \
	fi
	@latest=$$(find "$(DOCTOR_OUTDIR)" -type f -name '*.txt' -printf '%T@ %p\n' 2>/dev/null | sort -nr | head -1 | cut -d' ' -f2-); \
	if [ -z "$$latest" ]; then \
		echo "No text reports found. Run: make doctor"; \
		exit 1; \
	fi; \
	$${PAGER:-less} "$$latest"

doctor-json:
	@latest=$$(find "$(DOCTOR_OUTDIR)" -type f -name '*.json' -printf '%T@ %p\n' 2>/dev/null | sort -nr | head -1 | cut -d' ' -f2-); \
	if [ -z "$$latest" ]; then \
		echo "No JSON reports found. Run: make doctor"; \
		exit 1; \
	fi; \
	if command -v jq >/dev/null 2>&1; then jq . "$$latest"; else cat "$$latest"; fi

doctor-history:
	@if [ ! -d "$(DOCTOR_OUTDIR)" ]; then echo "No reports found"; exit 0; fi
	@find "$(DOCTOR_OUTDIR)" -maxdepth 1 -type f \( -name '*.txt' -o -name '*.json' \) \
		-printf '%TY-%Tm-%Td %TH:%TM  %f\n' | sort -r | head -20

doctor-clean:
	@echo "Removing generated VM Doctor reports from $(DOCTOR_OUTDIR)..."
	@rm -rf "$(DOCTOR_OUTDIR)"

doctor-install: doctor-build
	@sudo install -m 0755 "$(DOCTOR_BIN)" /usr/local/bin/vm-doctor
	@echo "Installed /usr/local/bin/vm-doctor"

doctor-install-timer: doctor-install
	@sudo install -m 0644 $(DOCTOR_DIR)/contrib/vm-doctor.service $(DOCTOR_DIR)/contrib/vm-doctor.timer /etc/systemd/system/
	@sudo systemctl daemon-reload
	@sudo systemctl enable --now vm-doctor.timer
	@systemctl list-timers vm-doctor.timer --no-pager

doctor-legacy-fix:
	@./bin/vm-doctor --fix

# Build cache only; asks before deleting. The full (dangerous) prune is
# `bin/vm-doctor --docker-prune`.
doctor-legacy-docker-cache:
	@docker builder prune

# ----------------------------------------------------------
# Network triage
# ----------------------------------------------------------

triage: triage-build triage-run

triage-build:
	$(call rust_cmd,$(TRIAGE_DIR),cargo build --release)

triage-run:
	$(call require_target,triage)
	@./$(TRIAGE_BIN) "$(TARGET)" --port "$(TRIAGE_PORT)"

triage-test:
	$(call rust_cmd,$(TRIAGE_DIR),cargo test)

triage-clippy:
	$(call rust_cmd,$(TRIAGE_DIR),cargo clippy --all-targets --all-features -- -D warnings)

triage-fmt:
	$(call rust_cmd,$(TRIAGE_DIR),cargo fmt --all -- --check)

triage-check: triage-fmt triage-clippy triage-test triage-build
	@echo "Network triage validation passed"

triage-json:
	$(call require_target,triage-json)
	@if [ ! -x "$(TRIAGE_BIN)" ]; then $(MAKE) --no-print-directory triage-build; fi
	@./$(TRIAGE_BIN) "$(TARGET)" --port "$(TRIAGE_PORT)" --format json

triage-debug:
	$(call require_target,triage-debug)
	$(call rust_cmd,$(TRIAGE_DIR),cargo run -- "$(TARGET)" --port "$(TRIAGE_PORT)")

# ----------------------------------------------------------
# Rust workspace
# ----------------------------------------------------------

tools-check:
	$(call rust_cmd,$(TOOLS_DIR),cargo fmt --all -- --check && \
		cargo clippy --workspace --all-targets --all-features --locked -- -D warnings && \
		cargo test --workspace --locked)
	@echo "Rust workspace validation passed"

# Static binaries that run on any x86_64 Linux host (no glibc dependency).
tools-dist:
	$(call rust_cmd,$(TOOLS_DIR),cargo build --release --locked --target $(MUSL_TARGET))
	@mkdir -p "$(DIST_DIR)"
	@for bin in vm-doctor net-triage; do \
		cp "$(TOOLS_TARGET)/$(MUSL_TARGET)/release/$$bin" "$(DIST_DIR)/$$bin-$(MUSL_TARGET)"; \
	done
	@cd "$(DIST_DIR)" && sha256sum *-$(MUSL_TARGET) > SHA256SUMS
	@ls -lh "$(DIST_DIR)"

# ----------------------------------------------------------
# Quality / security
# ----------------------------------------------------------

lint: shellcheck yaml-lint
	@echo "Basic lint checks completed"

shellcheck:
	@if command -v shellcheck >/dev/null 2>&1; then \
		grep -rlE '^#!.*\b(ba|da|z)?sh\b' bin scripts | xargs -r shellcheck; \
	else \
		echo "shellcheck is not installed; skipping"; \
	fi

yaml-lint:
	@if command -v yamllint >/dev/null 2>&1; then \
		yamllint .; \
	else \
		echo "yamllint is not installed; skipping"; \
	fi

dockerfile-lint:
	@find containers -name Dockerfile -print0 | while IFS= read -r -d '' file; do \
		echo "Linting $$file"; \
		docker run --rm -i -v "$(ROOT_DIR)/.hadolint.yaml:/.hadolint.yaml:ro" \
			hadolint/hadolint hadolint --config /.hadolint.yaml - < "$$file"; \
	done

security-scan:
	@for box in $(TOOLBOXES); do \
		if docker image inspect toolbox-$$box:latest >/dev/null 2>&1; then \
			echo "Scanning toolbox-$$box:latest"; \
			docker run --rm -v /var/run/docker.sock:/var/run/docker.sock \
				aquasec/trivy image toolbox-$$box:latest; \
		else \
			echo "Skipping toolbox-$$box:latest; image not built"; \
		fi; \
	done

ci-local:
	@./scripts/ci-local.sh

makefile-check:
	@echo "Validating Makefile..."
	@$(MAKE) --dry-run help >/dev/null
	@$(MAKE) --dry-run build >/dev/null
	@$(MAKE) --dry-run doctor-check >/dev/null
	@$(MAKE) --dry-run triage-check >/dev/null
	@$(MAKE) --dry-run tools-check >/dev/null
	@$(MAKE) --dry-run monitoring-check >/dev/null
	@$(MAKE) --dry-run prune >/dev/null
	@echo "Makefile validation passed"

# ----------------------------------------------------------
# Cleanup
# ----------------------------------------------------------

clean: clean-rust clean-reports clean-temp
	@echo "Repository cleanup complete!"

# As root: older versions of these targets left root-owned output behind.
clean-rust: RUST_USER := 0:0
clean-rust:
	@echo "Cleaning Rust build artifacts..."
	$(call rust_cmd,.,find . -type d -name target -prune -exec rm -rf {} +)
	@rm -rf "$(DIST_DIR)"

clean-reports:
	@echo "Cleaning test reports..."
	@rm -rf $(REPORTS_DIR)/* $(RUST_REPORTS_DIR)/*

clean-temp:
	@echo "Removing temporary files and empty directories..."
	@find . -type f \( -name "*.bak" -o -name "*.tmp" -o -name "*~" -o -name ".DS_Store" \) -delete
	@find . -type d -empty -not -path "./.git*" -delete

# ----------------------------------------------------------
# Maintenance
# ----------------------------------------------------------

prune:
	@docker system prune -f

prune-images:
	@docker image prune -f

prune-containers:
	@docker container prune -f

prune-build-cache:
	@docker builder prune -f

nuke:
	@echo "This will destroy Compose containers, volumes, and networks."
	@read -r -p "Type YES to continue: " confirm; \
	if [ "$$confirm" = "YES" ]; then \
		docker compose $(COMPOSE_PROFILES) down --volumes --remove-orphans; \
	else \
		echo "Aborted"; \
		exit 1; \
	fi
