FROM ubuntu:26.04

ENV DEBIAN_FRONTEND=noninteractive
ARG TRIVY_VERSION=v0.77.0
ARG SYFT_VERSION=v1.57.2
ARG GRYPE_VERSION=v0.122.1

RUN apt-get update && apt-get install -y \
    bash zsh git curl wget ca-certificates gnupg lsb-release \
    jq yq unzip vim nano less tree tmux \
    shellcheck yamllint python3-pip \
    && rm -rf /var/lib/apt/lists/*

RUN curl -sfL https://raw.githubusercontent.com/aquasecurity/trivy/main/contrib/install.sh \
    | sh -s -- -b /usr/local/bin "${TRIVY_VERSION}"

RUN curl -sSfL https://raw.githubusercontent.com/anchore/syft/main/install.sh \
    | sh -s -- -b /usr/local/bin "${SYFT_VERSION}"

RUN curl -sSfL https://raw.githubusercontent.com/anchore/grype/main/install.sh \
    | sh -s -- -b /usr/local/bin "${GRYPE_VERSION}"

WORKDIR /workspace
CMD ["/bin/bash"]
