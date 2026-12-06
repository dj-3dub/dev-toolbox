FROM ubuntu:26.04

ENV DEBIAN_FRONTEND=noninteractive
ARG TARGETARCH=amd64
ARG ORAS_VERSION=1.4.0
ARG CRANE_VERSION=v0.22.1

RUN apt-get update && apt-get install -y \
    bash zsh git curl wget ca-certificates gnupg lsb-release \
    jq yq skopeo podman buildah docker.io tar gzip \
    && rm -rf /var/lib/apt/lists/*

RUN curl -fsSL -o /tmp/oras.tar.gz \
    "https://github.com/oras-project/oras/releases/download/v${ORAS_VERSION}/oras_${ORAS_VERSION}_linux_${TARGETARCH}.tar.gz" \
    && tar -xzf /tmp/oras.tar.gz -C /usr/local/bin oras \
    && rm /tmp/oras.tar.gz

RUN arch="$([ "${TARGETARCH}" = amd64 ] && echo x86_64 || echo "${TARGETARCH}")" \
    && curl -fsSL -o /tmp/crane.tar.gz \
    "https://github.com/google/go-containerregistry/releases/download/${CRANE_VERSION}/go-containerregistry_Linux_${arch}.tar.gz" \
    && tar -xzf /tmp/crane.tar.gz -C /usr/local/bin crane \
    && rm /tmp/crane.tar.gz

WORKDIR /workspace
CMD ["/bin/bash"]
