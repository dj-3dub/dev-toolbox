# ==========================================================
# 🛠️  Dev Toolbox Master Makefile — 2026
# ==========================================================

.DEFAULT_GOAL := help

SHELL := /bin/bash
.SHELLFLAGS := -eu -o pipefail -c
VERSION := $(shell cat VERSION 2>/dev/null || echo "0.0.0")
TOOLBOX_DIRS := $(sort $(dir $(wildcard containers/*/Dockerfile)))
TOOLBOXES := $(patsubst containers/%/,%,$(TOOLBOX_DIRS))

# ----------------------------------------------------------
# 🧠 Configuration
# ----------------------------------------------------------

UBUNTU_IMAGE := toolbox-ubuntu
DEBIAN_IMAGE := toolbox-debian
ROCKY_IMAGE := toolbox-rocky
KALI_IMAGE := toolbox-kali
ALPINE_IMAGE := toolbox-alpine
PYTHON_IMAGE := toolbox-python
KUBERNETES_IMAGE := toolbox-kubernetes
MONITORING_IMAGE := toolbox-monitoring
SECURITY_IMAGE := toolbox-security
OCI_IMAGE := toolbox-oci

WORKDIR := /workspace

TRIAGE_DIR := tools/net-triage-rs
TRIAGE_BIN := $(TRIAGE_DIR)/target/release/net-triage
TRIAGE_PORT := $(or $(PORT),443)

COMPOSE_PROFILES := --profile dev --profile monitoring --profile ci --profile dotnet --profile terraform
DEV_PROFILES := --profile dev --profile dotnet --profile terraform

COMMON_DOCKER_ARGS := \
	--privileged \
	--pid=host \
	-v /:/host \
	-v /var/run/docker.sock:/var/run/docker.sock \
	-v "$$(pwd)":$(WORKDIR) \
	-w $(WORKDIR)

.PHONY: help \
	preflight demo \
	build update \
	ubuntu debian rocky kali alpine python kubernetes monitoring-shell security oci \
	kali-up kali-shell rocky-up rocky-shell python-up python-shell \
	up-dev up-mon up-arcane up-all down rebuild ps logs \
	tf-shell dotnet-shell go-shell rust-shell rust-check \
	check doctor doctor-fix doctor-report doctor-docker-cache \
	triage triage-build triage-debug triage-json prune nuke lint security-scan \
	ci-local makefile-check dockerfile-lint version list-toolboxes

# ----------------------------------------------------------
# 📖 Help & Discovery
# ----------------------------------------------------------

help:
	@echo ""
	@echo "🌟 Dev Toolbox — SRE / Platform Control Center"
	@echo ""
	@echo "🧪 Validation:"
	@echo "  make preflight        - Verify Docker / Compose prerequisites"
	@echo "  make doctor           - Run vm-doctor"
	@echo "  make doctor-fix       - Auto-remediate issues"
	@echo "  make doctor-report    - View latest doctor report"
	@echo ""
	@echo "🏗️ Build / Update:"
	@echo "  make build            - Build all toolbox images"
	@echo "  make update           - Pull base images, rebuild, prune dangling images"
	@echo ""
	@echo "🐧 Ephemeral Toolbox Shells:"
	@echo "  make ubuntu           - Ubuntu toolbox"
	@echo "  make debian           - Debian toolbox"
	@echo "  make rocky            - Rocky Linux toolbox"
	@echo "  make kali             - Kali toolbox"
	@echo "  make alpine           - Alpine toolbox"
	@echo "  make python           - Python Automation toolbox"
	@echo "  make kubernetes       - Kubernetes toolbox"
	@echo "  make monitoring-shell - Monitoring toolbox"
	@echo "  make security         - Security / SBOM toolbox"
	@echo "  make oci              - OCI registry toolbox"
	@echo ""
	@echo "🕵️ Background / Attach Shells:"
	@echo "  make kali-up          - Start Kali in background"
	@echo "  make kali-shell       - Attach to running Kali"
	@echo "  make rocky-up         - Start Rocky in background"
	@echo "  make rocky-shell      - Attach to running Rocky"
	@echo "  make python-up        - Start Python toolbox in background"
	@echo "  make python-shell     - Attach to running Python toolbox"
	@echo ""
	@echo "🚀 Long-Running Stacks:"
	@echo "  make up-dev           - Dev toolchains"
	@echo "  make up-mon           - Monitoring stack"
	@echo "  make up-arcane        - Arcane isolated service"
	@echo "  make up-all           - Everything"
	@echo "  make down             - Stop all stacks"
	@echo "  make rebuild          - Rebuild from clean state"
	@echo ""
	@echo "🐚 Compose Service Shells:"
	@echo "  make tf-shell         - Attach to dev-terraform"
	@echo "  make dotnet-shell     - Attach to dev-dotnet"
	@echo "  make go-shell         - Ephemeral Go shell"
	@echo "  make rust-shell       - Ephemeral Rust shell"
	@echo "  make rust-check       - Verify Rust toolchain and Cargo utilities"
	@echo ""
	@echo "🩺 Health & Observability:"
	@echo "  make check            - Container health overview"
	@echo "  make ps               - docker compose ps"
	@echo "  make logs             - Tail compose logs"
	@echo "  make demo             - Run quick showcase flow"
	@echo ""
	@echo "🔍 Triage:"
	@echo "  make triage-build                      - Build optimized Rust triage binary"
	@echo "  make triage TARGET=example.com [PORT=443]"
	@echo "  make triage-json TARGET=example.com [PORT=443]"
	@echo "  make triage-debug TARGET=example.com [PORT=443]"
	@echo ""
	@echo "🧹 Quality / Security:"
	@echo "  make lint             - Run basic lint checks"
	@echo "  make security-scan    - Scan toolbox images with Trivy"
	@echo ""
	@echo "♻️ Maintenance:"
	@echo "  make prune            - Clean unused Docker resources"
	@echo "  make nuke             - Destroy stacks and volumes"
	@echo ""

# ----------------------------------------------------------
# ✅ Preflight Checks
# ----------------------------------------------------------

preflight:
	@echo "🔎 Running preflight checks..."
	@command -v docker >/dev/null 2>&1 || { echo "❌ docker not installed"; exit 1; }
	@docker info >/dev/null 2>&1 || { echo "❌ docker daemon not running"; exit 1; }
	@docker compose version >/dev/null 2>&1 || { echo "❌ docker compose not available"; exit 1; }
	@echo "✅ preflight checks passed"

demo:
	@echo "🎬 Running Dev Toolbox demo..."
	@$(MAKE) preflight
	@$(MAKE) check
	@$(MAKE) doctor || true

# ----------------------------------------------------------
# 🏗️ Build / Update
# ----------------------------------------------------------

build:
	@echo "🏗️ Building all discovered toolbox images..."
	@for box in $(TOOLBOXES); do \
		echo "➡️  Building toolbox-$$box"; \
		docker build \
			-t toolbox-$$box:latest \
			-f containers/$$box/Dockerfile \
			containers/$$box; \
	done

update:
	@echo "⬆️ Pulling base images and rebuilding toolbox..."
	docker pull ubuntu:26.04 || true
	docker pull ubuntu:24.04 || true
	docker pull debian:trixie || true
	docker pull alpine:3.22 || true
	docker pull python:3.14-slim || true
	$(MAKE) build
	docker image prune -f

# ----------------------------------------------------------
# 🐧 Ephemeral Toolbox Shells
# ----------------------------------------------------------

ubuntu:
	@echo "🐧 Ubuntu toolbox..."
	docker build -t $(UBUNTU_IMAGE) -f containers/ubuntu/Dockerfile containers/ubuntu
	-@docker rm -f dev-ubuntu 2>/dev/null || true
	docker run --rm -it --name dev-ubuntu $(COMMON_DOCKER_ARGS) $(UBUNTU_IMAGE)

debian:
	@echo "🧰 Debian toolbox..."
	docker build -t $(DEBIAN_IMAGE) -f containers/debian/Dockerfile containers/debian
	-@docker rm -f dev-debian 2>/dev/null || true
	docker run --rm -it --name dev-debian $(COMMON_DOCKER_ARGS) $(DEBIAN_IMAGE)

rocky:
	@echo "🪨 Rocky Linux toolbox..."
	docker build -t $(ROCKY_IMAGE) -f containers/rocky/Dockerfile containers/rocky
	-@docker rm -f dev-rocky 2>/dev/null || true
	docker run --rm -it --name dev-rocky $(COMMON_DOCKER_ARGS) $(ROCKY_IMAGE)

kali:
	@echo "🕵️ Kali toolbox..."
	docker build -t $(KALI_IMAGE) -f containers/kali/Dockerfile containers/kali
	-@docker rm -f dev-kali 2>/dev/null || true
	docker run --rm -it --name dev-kali $(COMMON_DOCKER_ARGS) $(KALI_IMAGE) /bin/bash

alpine:
	@echo "🏔️ Alpine toolbox..."
	docker build -t $(ALPINE_IMAGE) -f containers/alpine/Dockerfile containers/alpine
	-@docker rm -f dev-alpine 2>/dev/null || true
	docker run --rm -it --name dev-alpine $(COMMON_DOCKER_ARGS) $(ALPINE_IMAGE)

python:
	@echo "🐍 Python Automation toolbox..."
	docker build -t $(PYTHON_IMAGE) -f containers/python/Dockerfile containers/python
	-@docker rm -f dev-python 2>/dev/null || true
	docker run --rm -it \
		--name dev-python \
		$(COMMON_DOCKER_ARGS) \
		-v "$${HOME}/.aws:/root/.aws:ro" \
		$(PYTHON_IMAGE) \
		/bin/bash

kubernetes:
	@echo "☸️ Kubernetes toolbox..."
	docker build -t $(KUBERNETES_IMAGE) -f containers/kubernetes/Dockerfile containers/kubernetes
	-@docker rm -f dev-kubernetes 2>/dev/null || true
	docker run --rm -it --name dev-kubernetes $(COMMON_DOCKER_ARGS) $(KUBERNETES_IMAGE)

monitoring-shell:
	@echo "📊 Monitoring toolbox..."
	docker build -t $(MONITORING_IMAGE) -f containers/monitoring/Dockerfile containers/monitoring
	-@docker rm -f dev-monitoring 2>/dev/null || true
	docker run --rm -it --name dev-monitoring $(COMMON_DOCKER_ARGS) $(MONITORING_IMAGE)

security:
	@echo "🛡️ Security toolbox..."
	docker build -t $(SECURITY_IMAGE) -f containers/security/Dockerfile containers/security
	-@docker rm -f dev-security 2>/dev/null || true
	docker run --rm -it --name dev-security $(COMMON_DOCKER_ARGS) $(SECURITY_IMAGE)

oci:
	@echo "📦 OCI toolbox..."
	docker build -t $(OCI_IMAGE) -f containers/oci/Dockerfile containers/oci
	-@docker rm -f dev-oci 2>/dev/null || true
	docker run --rm -it --name dev-oci $(COMMON_DOCKER_ARGS) $(OCI_IMAGE)

# ----------------------------------------------------------
# 🕵️ Background / Attach Shells
# ----------------------------------------------------------

kali-up:
	@echo "🕵️ Starting Kali in background..."
	docker build -t $(KALI_IMAGE) -f containers/kali/Dockerfile containers/kali
	-@docker rm -f dev-kali 2>/dev/null || true
	docker run -d --name dev-kali $(COMMON_DOCKER_ARGS) $(KALI_IMAGE) tail -f /dev/null

kali-shell:
	@echo "🔐 Entering Kali shell..."
	docker exec -it dev-kali bash || echo "dev-kali not running. Try: make kali or make kali-up"

rocky-up:
	@echo "🪨 Starting Rocky in background..."
	docker build -t $(ROCKY_IMAGE) -f containers/rocky/Dockerfile containers/rocky
	-@docker rm -f dev-rocky 2>/dev/null || true
	docker run -d --name dev-rocky $(COMMON_DOCKER_ARGS) $(ROCKY_IMAGE) tail -f /dev/null

rocky-shell:
	@echo "🔐 Entering Rocky shell..."
	docker exec -it dev-rocky zsh || echo "dev-rocky not running. Try: make rocky or make rocky-up"

python-up:
	@echo "🐍 Starting Python toolbox in background..."
	docker build -t $(PYTHON_IMAGE) -f containers/python/Dockerfile containers/python
	-@docker rm -f dev-python 2>/dev/null || true
	docker run -d \
		--name dev-python \
		$(COMMON_DOCKER_ARGS) \
		-v "$${HOME}/.aws:/root/.aws:ro" \
		$(PYTHON_IMAGE) \
		tail -f /dev/null

python-shell:
	@echo "🐍 Entering Python toolbox..."
	docker exec -it dev-python bash || echo "dev-python not running. Try: make python or make python-up"

# ----------------------------------------------------------
# 🚀 Docker Compose Stacks
# ----------------------------------------------------------

up-dev:
	@echo "🚀 Starting Development Stacks..."
	docker compose $(DEV_PROFILES) up -d

up-mon:
	@echo "📊 Starting Monitoring Stack..."
	docker compose --profile monitoring up -d

up-arcane:
	@echo "🔮 Spinning up arcane..."
	docker compose $(DEV_PROFILES) up -d arcane

up-all:
	@echo "🌐 Starting full toolbox stack..."
	docker compose $(COMPOSE_PROFILES) up -d

down:
	@echo "🛑 Stopping all stacks..."
	docker compose $(COMPOSE_PROFILES) down --remove-orphans

rebuild: nuke
	@echo "🔁 Rebuilding toolbox from clean state..."
	docker compose $(COMPOSE_PROFILES) up -d --build

ps:
	@docker compose ps

logs:
	@docker compose logs --tail=100 -f

# ----------------------------------------------------------
# 🧪 Compose Service Shells
# ----------------------------------------------------------

tf-shell:
	@if ! docker ps --format '{{.Names}}' | grep -q '^dev-terraform$$'; then \
		echo "dev-terraform not running. Try: make up-dev"; \
		exit 1; \
	fi
	docker exec -it dev-terraform sh

dotnet-shell:
	@echo "🟣 .NET shell..."
	docker exec -it dev-dotnet bash

go-shell:
	@echo "🐹 Go shell..."
	docker compose --profile dev run --rm --entrypoint bash go

rust-shell:
	@echo "🦀 Rust shell..."
	docker compose --profile dev run --rm --entrypoint bash rust

# ----------------------------------------------------------
# 🩺 Health, Diagnostics & Observability
# ----------------------------------------------------------

check:
	@echo "🏥 Checking Compose service health..."
	@docker compose $(COMPOSE_PROFILES) ps
	@echo ""
	@echo "📦 Ephemeral/background containers:"
	@for c in dev-ubuntu dev-debian dev-rocky dev-kali dev-alpine dev-python dev-kubernetes dev-monitoring dev-security dev-oci; do \
		if docker ps --format '{{.Names}}' | grep -q "^$$c$$"; then \
			echo "✅ $$c: RUNNING"; \
		else \
			echo "⚪ $$c: NOT RUNNING"; \
		fi \
	done

rust-check:
	@docker compose --profile dev run --rm --entrypoint bash rust -lc '\
		rustc --version && \
		cargo --version && \
		cargo binstall -V && \
		cargo audit --version && \
		cargo expand --version && \
		rustup target list --installed'

# ----------------------------------------------------------
# 🧑‍⚕️ vm-doctor
# ----------------------------------------------------------

doctor:
	@./bin/vm-doctor

doctor-fix:
	@./bin/vm-doctor --fix

doctor-docker-cache:
	@./bin/vm-doctor --docker-prune

doctor-report:
	@if [ ! -d "./reports" ]; then \
		echo "❌ reports directory does not exist."; \
		echo "Run: make doctor"; \
		exit 0; \
	fi
	@if ! ls ./reports/vm_doctor_* >/dev/null 2>&1; then \
		echo "❌ No vm-doctor reports found."; \
		echo "Run: make doctor"; \
		exit 0; \
	fi
	@ls -1t ./reports/vm_doctor_* | head -1 | xargs -r less

# ----------------------------------------------------------
# 🔍 Network Triage
# ----------------------------------------------------------

triage-build:
	@echo "🦀 Building Rust network triage utility..."
	@docker compose --profile dev run --rm \
		--entrypoint bash \
		rust \
		-lc 'cd $(TRIAGE_DIR) && cargo build --release'

triage:
ifndef TARGET
	$(error TARGET is required. Example: make triage TARGET=example.com)
endif
	@docker compose --profile dev run --rm \
		--entrypoint bash \
		rust \
		-lc 'if [ ! -x "$(TRIAGE_BIN)" ]; then \
			echo "Rust triage binary not found; building it first..."; \
			cd $(TRIAGE_DIR) && cargo build --release; \
			cd /workspace; \
		fi; \
		$(TRIAGE_BIN) "$(TARGET)" --port "$(TRIAGE_PORT)"'

triage-json:
ifndef TARGET
	$(error TARGET is required. Example: make triage-json TARGET=example.com)
endif
	@docker compose --profile dev run --rm \
		--entrypoint bash \
		rust \
		-lc 'if [ ! -x "$(TRIAGE_BIN)" ]; then \
			cd $(TRIAGE_DIR) && cargo build --release; \
			cd /workspace; \
		fi; \
		$(TRIAGE_BIN) "$(TARGET)" --port "$(TRIAGE_PORT)" --format json'

triage-debug:
ifndef TARGET
	$(error TARGET is required. Example: make triage-debug TARGET=example.com)
endif
	@docker compose --profile dev run --rm \
		--entrypoint bash \
		rust \
		-lc 'cd $(TRIAGE_DIR) && \
			cargo run -- "$(TARGET)" --port "$(TRIAGE_PORT)"'

# ----------------------------------------------------------
# 🧹 Quality / Security
# ----------------------------------------------------------

lint:
	@echo "🧹 Running basic repo lint..."
	@command -v shellcheck >/dev/null 2>&1 && shellcheck bin/* || true
	@command -v yamllint >/dev/null 2>&1 && yamllint . || true
	@echo "✅ lint pass complete"

security-scan:
	@echo "🔎 Scanning discovered toolbox images with Trivy..."
	@for box in $(TOOLBOXES); do \
		echo "Scanning toolbox-$$box:latest"; \
		docker run --rm \
			-v /var/run/docker.sock:/var/run/docker.sock \
			aquasec/trivy image toolbox-$$box:latest || true; \
	done

version:
	@echo "$(VERSION)"

makefile-check:
	@echo "🧪 Validating Makefile..."
	@make --dry-run help >/dev/null
	@make --dry-run build >/dev/null
	@make --dry-run update >/dev/null
	@echo "✅ Makefile validation passed"

dockerfile-lint:
	@echo "🐳 Running Hadolint against discovered Dockerfiles..."
	@find containers -name Dockerfile -print0 | while IFS= read -r -d '' file; do \
		echo "Linting $$file"; \
		docker run --rm -i hadolint/hadolint < "$$file" || true; \
	done

ci-local:
	@./scripts/ci-local.sh

list-toolboxes:
	@echo "🧰 Discovered toolboxes:"
	@for box in $(TOOLBOXES); do \
		echo "  - $$box"; \
	done

# ----------------------------------------------------------
# ♻️ Maintenance
# ----------------------------------------------------------

prune:
	@echo "🧹 Removing orphaned Docker resources..."
	docker system prune -f

nuke:
	@echo "☢️  This will destroy containers, volumes, and networks."
	@read -r -p "Type YES to continue: " confirm; \
	if [ "$$confirm" = "YES" ]; then \
		echo "💥 Proceeding with destructive cleanup..."; \
		docker compose $(COMPOSE_PROFILES) down --volumes --remove-orphans; \
	else \
		echo "Aborted."; \
	fi
