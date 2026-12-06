# ==============================
# PowerShell Automation Toolbox
# ==============================

# .NET 9 reached end of support Nov 2026; the 10.0 (LTS) SDK image includes pwsh
FROM mcr.microsoft.com/dotnet/sdk:10.0

ENV DEBIAN_FRONTEND=noninteractive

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
    unzip \
    iputils-ping \
    dnsutils \
    openssh-client \
    && apt-get clean \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /workspace

CMD ["pwsh"]
