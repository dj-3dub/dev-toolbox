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
ENV HOME=/root

# Install Rust and the musl target for static Linux binaries.
RUN curl -sSf https://sh.rustup.rs | sh -s -- -y && \
    /root/.cargo/bin/rustup target add x86_64-unknown-linux-musl

ENV PATH="/root/.cargo/bin:${PATH}"

# Install cargo-binstall, then common Rust development and security tools.
RUN curl -L --proto '=https' --tlsv1.2 -sSf \
    https://raw.githubusercontent.com/cargo-bins/cargo-binstall/main/install-from-binstall-release.sh \
    | bash

RUN cargo binstall -y cargo-expand cargo-audit

RUN echo 'source $HOME/.cargo/env' >> /root/.bashrc

ENTRYPOINT ["tail", "-f", "/dev/null"]
