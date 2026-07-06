FROM ubuntu:24.04

ENV DEBIAN_FRONTEND=noninteractive
ENV ORAS_VERSION=1.3.2

RUN apt-get update && apt-get install -y \
    bash zsh git curl wget ca-certificates gnupg lsb-release \
    jq yq skopeo podman buildah docker.io tar gzip \
    && rm -rf /var/lib/apt/lists/*

RUN curl -fsSL -o /tmp/oras.tar.gz \
    "https://github.com/oras-project/oras/releases/download/v${ORAS_VERSION}/oras_${ORAS_VERSION}_linux_amd64.tar.gz" \
    && tar -xzf /tmp/oras.tar.gz -C /usr/local/bin oras \
    && rm /tmp/oras.tar.gz

RUN curl -fsSL -o /tmp/crane.tar.gz \
    https://github.com/google/go-containerregistry/releases/latest/download/go-containerregistry_Linux_x86_64.tar.gz \
    && tar -xzf /tmp/crane.tar.gz -C /usr/local/bin crane \
    && rm /tmp/crane.tar.gz

WORKDIR /workspace
CMD ["/bin/bash"]
