FROM debian:13-slim

ENV DEBIAN_FRONTEND=noninteractive

# Install build, static-linking, debugging, and connectivity tools.
RUN apt-get update && apt-get install -y --no-install-recommends \
    curl \
    build-essential \
    pkg-config \
    libssl-dev \
    cmake \
    clang \
    llvm \
    musl-tools \
    gdb \
    file \
    iproute2 \
    mtr-tiny \
    iputils-ping \
    ca-certificates \
    git \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /workspace

# Install Rust and the musl target for static Linux binaries. It lives outside
# /root so the image also works with `docker run --user`.
ENV RUSTUP_HOME=/usr/local/rustup \
    CARGO_HOME=/usr/local/cargo \
    PATH="/cargo/bin:/usr/local/cargo/bin:${PATH}"
RUN curl -sSf https://sh.rustup.rs | sh -s -- -y --no-modify-path && \
    rustup target add x86_64-unknown-linux-musl && \
    chmod -R a+rwX "${RUSTUP_HOME}"

# Install cargo-binstall, then common Rust development and security tools.
RUN curl -L --proto '=https' --tlsv1.2 -sSf \
    https://raw.githubusercontent.com/cargo-bins/cargo-binstall/main/install-from-binstall-release.sh \
    | bash

RUN cargo binstall -y cargo-expand cargo-audit

# From here on, Cargo's downloads and installs go to a directory any user can
# write to. The Makefile mounts a volume there and checks for this setting.
RUN install -d -m 1777 /cargo /home/toolbox
ENV CARGO_HOME=/cargo HOME=/home/toolbox

ENTRYPOINT ["tail", "-f", "/dev/null"]
