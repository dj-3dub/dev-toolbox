FROM ubuntu:26.04

ENV DEBIAN_FRONTEND=noninteractive
ARG TARGETARCH=amd64
ARG LOKI_VERSION=v3.7.11

RUN apt-get update && apt-get install -y \
    bash zsh git curl wget ca-certificates gnupg lsb-release \
    jq yq vim nano less tree tmux htop btop procps unzip \
    prometheus-node-exporter prometheus-alertmanager \
    && rm -rf /var/lib/apt/lists/*

RUN curl -fsSL -o /tmp/logcli.zip \
    "https://github.com/grafana/loki/releases/download/${LOKI_VERSION}/logcli-linux-${TARGETARCH}.zip" \
    && unzip /tmp/logcli.zip -d /usr/local/bin \
    && mv /usr/local/bin/"logcli-linux-${TARGETARCH}" /usr/local/bin/logcli \
    && chmod +x /usr/local/bin/logcli \
    && rm /tmp/logcli.zip

WORKDIR /workspace
CMD ["/bin/bash"]
