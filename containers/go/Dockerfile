FROM golang:1.27.5-trixie

ENV DEBIAN_FRONTEND=noninteractive
ENV CGO_ENABLED=0
ENV GO111MODULE=on

RUN apt-get update && apt-get install -y --no-install-recommends \
    bash \
    git \
    curl \
    wget \
    ca-certificates \
    vim \
    nano \
    jq \
    less \
    tree \
    make \
    build-essential \
    && apt-get clean \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /workspace

CMD ["/bin/bash"]
