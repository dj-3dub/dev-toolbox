# ==============================
# Python Automation / SRE Toolbox
# ==============================

FROM python:3.14-slim-trixie

ENV PYTHONDONTWRITEBYTECODE=1
ENV PYTHONUNBUFFERED=1
ENV PIP_NO_CACHE_DIR=1

WORKDIR /app

RUN apt-get update && apt-get install -y --no-install-recommends \
    bash \
    git \
    vim \
    nano \
    curl \
    wget \
    ca-certificates \
    iputils-ping \
    dnsutils \
    net-tools \
    iproute2 \
    openssh-client \
    jq \
    less \
    tree \
    && apt-get clean \
    && rm -rf /var/lib/apt/lists/*

COPY requirements.txt .

RUN python -m pip install --upgrade pip setuptools wheel \
    && pip install --no-cache-dir -r requirements.txt

CMD ["python3"]
