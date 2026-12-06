FROM ubuntu:26.04

ENV DEBIAN_FRONTEND=noninteractive
ARG TARGETARCH=amd64
ARG KUBECTL_VERSION=v1.37.3
ARG HELM_VERSION=v4.3.2

RUN apt-get update && apt-get install -y \
    bash zsh curl wget git ca-certificates gnupg lsb-release \
    jq yq fzf ripgrep fd-find bat tree tmux vim nano unzip \
    apt-transport-https software-properties-common \
    && rm -rf /var/lib/apt/lists/*

RUN curl -fsSL "https://get.helm.sh/helm-${HELM_VERSION}-linux-${TARGETARCH}.tar.gz" \
    | tar -xz -C /usr/local/bin --strip-components=1 "linux-${TARGETARCH}/helm"

RUN curl -fsSL -o /usr/local/bin/kubectl \
    "https://dl.k8s.io/release/${KUBECTL_VERSION}/bin/linux/${TARGETARCH}/kubectl" \
    && chmod +x /usr/local/bin/kubectl

WORKDIR /workspace
CMD ["/bin/bash"]
