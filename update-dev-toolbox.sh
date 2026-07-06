#!/usr/bin/env bash
set -euo pipefail

mkdir -p containers/{alpine,kubernetes,monitoring,security,oci}

# Normalize arcane directory
if [ -d "arcane" ] && [ ! -d "arcane" ]; then
  git mv arcane arcane 2>/dev/null || mv arcane arcane
fi

grep -RIl "arcane" . | xargs -r sed -i 's/arcane/arcane/g'

cat > containers/alpine/Dockerfile <<'DOCKER'
FROM alpine:3.22

RUN apk add --no-cache \
    bash zsh git curl wget ca-certificates openssh-client \
    bind-tools iproute2 iputils net-tools tcpdump nmap mtr \
    jq yq fzf ripgrep fd bat eza tree tmux htop btop \
    docker-cli docker-cli-compose podman skopeo

WORKDIR /workspace
CMD ["/bin/bash"]
DOCKER

cat > containers/kubernetes/Dockerfile <<'DOCKER'
FROM ubuntu:24.04

ENV DEBIAN_FRONTEND=noninteractive

RUN apt-get update && apt-get install -y \
    bash zsh curl wget git ca-certificates gnupg lsb-release \
    jq yq fzf ripgrep fd-find bat tree tmux vim nano unzip \
    apt-transport-https software-properties-common \
    && rm -rf /var/lib/apt/lists/*

RUN curl -fsSL https://packages.cloud.google.com/apt/doc/apt-key.gpg \
    | gpg --dearmor -o /usr/share/keyrings/kubernetes-archive-keyring.gpg || true

RUN curl -fsSL https://raw.githubusercontent.com/helm/helm/main/scripts/get-helm-3 | bash

RUN curl -fsSL -o /usr/local/bin/kubectl \
    "https://dl.k8s.io/release/$(curl -fsSL https://dl.k8s.io/release/stable.txt)/bin/linux/amd64/kubectl" \
    && chmod +x /usr/local/bin/kubectl

RUN curl -fsSL -o /usr/local/bin/k9s.tar.gz \
    https://github.com/derailed/k9s/releases/latest/download/k9s_Linux_amd64.tar.gz \
    && tar -xzf /usr/local/bin/k9s.tar.gz -C /usr/local/bin k9s \
    && rm /usr/local/bin/k9s.tar.gz

WORKDIR /workspace
CMD ["/bin/bash"]
DOCKER

cat > containers/monitoring/Dockerfile <<'DOCKER'
FROM ubuntu:24.04

ENV DEBIAN_FRONTEND=noninteractive

RUN apt-get update && apt-get install -y \
    bash zsh git curl wget ca-certificates gnupg lsb-release \
    jq yq vim nano less tree tmux htop btop procps \
    prometheus-node-exporter prometheus-alertmanager \
    && rm -rf /var/lib/apt/lists/*

RUN curl -fsSL -o /usr/local/bin/logcli.zip \
    https://github.com/grafana/loki/releases/latest/download/logcli-linux-amd64.zip \
    && apt-get update && apt-get install -y unzip \
    && unzip /usr/local/bin/logcli.zip -d /usr/local/bin \
    && mv /usr/local/bin/logcli-linux-amd64 /usr/local/bin/logcli \
    && chmod +x /usr/local/bin/logcli \
    && rm /usr/local/bin/logcli.zip \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /workspace
CMD ["/bin/bash"]
DOCKER

cat > containers/security/Dockerfile <<'DOCKER'
FROM ubuntu:24.04

ENV DEBIAN_FRONTEND=noninteractive

RUN apt-get update && apt-get install -y \
    bash zsh git curl wget ca-certificates gnupg lsb-release \
    jq yq unzip vim nano less tree tmux \
    shellcheck yamllint python3-pip \
    && rm -rf /var/lib/apt/lists/*

RUN curl -sfL https://raw.githubusercontent.com/aquasecurity/trivy/main/contrib/install.sh \
    | sh -s -- -b /usr/local/bin

RUN curl -sSfL https://raw.githubusercontent.com/anchore/syft/main/install.sh \
    | sh -s -- -b /usr/local/bin

RUN curl -sSfL https://raw.githubusercontent.com/anchore/grype/main/install.sh \
    | sh -s -- -b /usr/local/bin

RUN curl -sSfL https://raw.githubusercontent.com/sigstore/cosign/main/release/cosign-release.sh \
    | sh -s -- -b /usr/local/bin || true

WORKDIR /workspace
CMD ["/bin/bash"]
DOCKER

cat > containers/oci/Dockerfile <<'DOCKER'
FROM ubuntu:24.04

ENV DEBIAN_FRONTEND=noninteractive

RUN apt-get update && apt-get install -y \
    bash zsh git curl wget ca-certificates gnupg lsb-release \
    jq yq skopeo podman buildah docker.io \
    && rm -rf /var/lib/apt/lists/*

RUN curl -fsSL -o /usr/local/bin/oras.tar.gz \
    https://github.com/oras-project/oras/releases/latest/download/oras_linux_amd64.tar.gz \
    && tar -xzf /usr/local/bin/oras.tar.gz -C /usr/local/bin oras \
    && rm /usr/local/bin/oras.tar.gz

RUN curl -fsSL -o /usr/local/bin/crane.tar.gz \
    https://github.com/google/go-containerregistry/releases/latest/download/go-containerregistry_Linux_x86_64.tar.gz \
    && tar -xzf /usr/local/bin/crane.tar.gz -C /usr/local/bin crane \
    && rm /usr/local/bin/crane.tar.gz

WORKDIR /workspace
CMD ["/bin/bash"]
DOCKER

cat >> Makefile <<'MAKE'

# ----------------------------------------------------------
# 🧰 Added Toolbox Images
# ----------------------------------------------------------

ALPINE_IMAGE := toolbox-alpine
KUBERNETES_IMAGE := toolbox-kubernetes
MONITORING_IMAGE := toolbox-monitoring
SECURITY_IMAGE := toolbox-security
OCI_IMAGE := toolbox-oci

build:
	@echo "🏗️ Building all toolbox images..."
	docker build -t $(UBUNTU_IMAGE) -f containers/ubuntu/Dockerfile containers/ubuntu
	docker build -t $(DEBIAN_IMAGE) -f containers/debian/Dockerfile containers/debian
	docker build -t $(ROCKY_IMAGE) -f containers/rocky/Dockerfile containers/rocky
	docker build -t $(KALI_IMAGE) -f containers/kali/Dockerfile containers/kali
	docker build -t $(ALPINE_IMAGE) -f containers/alpine/Dockerfile containers/alpine
	docker build -t $(KUBERNETES_IMAGE) -f containers/kubernetes/Dockerfile containers/kubernetes
	docker build -t $(MONITORING_IMAGE) -f containers/monitoring/Dockerfile containers/monitoring
	docker build -t $(SECURITY_IMAGE) -f containers/security/Dockerfile containers/security
	docker build -t $(OCI_IMAGE) -f containers/oci/Dockerfile containers/oci

update:
	@echo "⬆️ Pulling base images and rebuilding toolbox..."
	docker pull alpine:3.22
	docker pull ubuntu:24.04
	$(MAKE) build
	docker image prune -f

alpine:
	@echo "🏔️ Alpine toolbox..."
	docker build -t $(ALPINE_IMAGE) -f containers/alpine/Dockerfile containers/alpine
	-@docker rm -f dev-alpine 2>/dev/null || true
	docker run --rm -it --name dev-alpine $(COMMON_DOCKER_ARGS) $(ALPINE_IMAGE)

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

lint:
	@echo "🧹 Running basic repo lint..."
	@command -v shellcheck >/dev/null 2>&1 && shellcheck bin/* scripts/*.sh 2>/dev/null || true
	@command -v yamllint >/dev/null 2>&1 && yamllint . || true
	@echo "✅ lint pass complete"

security-scan:
	@echo "🔎 Scanning toolbox images with Trivy..."
	docker run --rm -v /var/run/docker.sock:/var/run/docker.sock aquasec/trivy image $(UBUNTU_IMAGE) || true
	docker run --rm -v /var/run/docker.sock:/var/run/docker.sock aquasec/trivy image $(DEBIAN_IMAGE) || true
	docker run --rm -v /var/run/docker.sock:/var/run/docker.sock aquasec/trivy image $(ROCKY_IMAGE) || true
	docker run --rm -v /var/run/docker.sock:/var/run/docker.sock aquasec/trivy image $(ALPINE_IMAGE) || true

py-shell: python
MAKE

echo "✅ Dev Toolbox update staged."
echo ""
echo "Next commands:"
echo "  make update"
echo "  make alpine"
echo "  make kubernetes"
echo "  make security"
echo "  make oci"
