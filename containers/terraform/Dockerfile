# Using Debian 13 (Trixie) for a modern base
FROM debian:trixie-slim

ENV DEBIAN_FRONTEND=noninteractive
SHELL ["/bin/bash", "-o", "pipefail", "-c"]

# Every tool below is pinned and downloaded straight from its GitHub release,
# then checked against the release's published SHA-256. Upstream install
# scripts look up "latest" through the GitHub API, which is rate-limited on
# shared CI runners and made builds fail at random.
ARG TARGETARCH=amd64
ARG TERRAFORM_VERSION=1.17.3
ARG TFLINT_VERSION=v0.66.0
# tfsec is in maintenance (merged into Trivy); v1.28.14 is its final release.
ARG TFSEC_VERSION=v1.28.14
ARG INFRACOST_VERSION=v0.10.54
ARG TFSWITCH_VERSION=v1.22.0

# 1. Install System Basics
RUN apt-get update && apt-get install -y --no-install-recommends \
    curl unzip git ca-certificates jq gnupg && \
    rm -rf /var/lib/apt/lists/*

# 2. Install Terraform CLI from HashiCorp's signed apt repository
RUN curl -fsSL https://apt.releases.hashicorp.com/gpg | gpg --dearmor -o /usr/share/keyrings/hashicorp-archive-keyring.gpg && \
    echo "deb [signed-by=/usr/share/keyrings/hashicorp-archive-keyring.gpg] https://apt.releases.hashicorp.com trixie main" > /etc/apt/sources.list.d/hashicorp.list && \
    apt-get update && apt-get install -y --no-install-recommends "terraform=${TERRAFORM_VERSION}-*" && \
    rm -rf /var/lib/apt/lists/*

WORKDIR /tmp/install

# 3. TFLint (deep validation for AWS/Azure/GCP)
RUN base="https://github.com/terraform-linters/tflint/releases/download/${TFLINT_VERSION}" \
    && file="tflint_linux_${TARGETARCH}.zip" \
    && curl -fsSLO "${base}/${file}" \
    && curl -fsSL "${base}/checksums.txt" | grep " ${file}\$" | sha256sum -c - \
    && unzip -o "${file}" -d /usr/local/bin \
    && rm -f ./*

# 4. tfsec (security scanning)
RUN base="https://github.com/aquasecurity/tfsec/releases/download/${TFSEC_VERSION}" \
    && file="tfsec-linux-${TARGETARCH}" \
    && curl -fsSLO "${base}/${file}" \
    && curl -fsSL "${base}/tfsec_checksums.txt" | grep " ${file}\$" | sha256sum -c - \
    && install -m 0755 "${file}" /usr/local/bin/tfsec \
    && rm -f ./*

# 5. Infracost (cloud cost estimates)
RUN base="https://github.com/infracost/infracost/releases/download/${INFRACOST_VERSION}" \
    && file="infracost-linux-${TARGETARCH}.tar.gz" \
    && curl -fsSLO "${base}/${file}" \
    && curl -fsSL "${base}/${file}.sha256" | sha256sum -c - \
    && tar -xzf "${file}" \
    && install -m 0755 "infracost-linux-${TARGETARCH}" /usr/local/bin/infracost \
    && rm -f ./*

# 6. tfswitch (Terraform version management)
RUN base="https://github.com/warrensbox/terraform-switcher/releases/download/${TFSWITCH_VERSION}" \
    && file="terraform-switcher_${TFSWITCH_VERSION}_linux_${TARGETARCH}.tar.gz" \
    && curl -fsSLO "${base}/${file}" \
    && curl -fsSL "${base}/terraform-switcher_${TFSWITCH_VERSION}_checksums.txt" | grep " ${file}\$" | sha256sum -c - \
    && tar -xzf "${file}" tfswitch \
    && install -m 0755 tfswitch /usr/local/bin/tfswitch \
    && rm -f ./*

WORKDIR /workspace
CMD ["terraform", "--version"]
