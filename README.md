<p align="center">
  <img src="assets/banner.png" alt="Dev Toolbox Banner" width="100%">
</p>

# Architecture

<p align="center">
  <img src="assets/architecture.png" alt="Dev Toolbox Architecture" width="100%">
</p>

# Overview

Dev Toolbox is a **containerized Platform Engineering workstation** that provides fast, reproducible environments for infrastructure engineering.

Rather than installing dozens of tools directly on a workstation, Dev Toolbox provides purpose-built containers that can be launched in seconds for specific operational tasks.

The platform is designed for:

* Platform Engineers
* Systems Engineers
* Site Reliability Engineers (SRE)
* DevOps Engineers
* Cloud Engineers
* Infrastructure Engineers
* Homelab enthusiasts

Every toolbox is isolated, disposable, version-controlled, and reproducible.

---

# Vision

Infrastructure problems should never begin with:

> *"Give me five minutes while I install the tools."*

Instead, every engineering environment should already exist, fully configured and immediately available.

**Tools are not installed during an incident—they are already deployed, standardized, and ready to use.**

This philosophy reduces:

* setup time
* configuration drift
* operational toil
* troubleshooting friction

while improving consistency across every engineering workflow.

---

# The Problem

Engineering teams commonly encounter:

* inconsistent tooling
* dependency conflicts
* manual workstation setup
* undocumented troubleshooting processes
* excessive context switching
* configuration drift

Every minute spent preparing an environment is a minute not spent solving the problem.

---

# The Solution

Dev Toolbox provides a collection of specialized engineering environments that launch instantly through a single interface.

Instead of one giant "Swiss Army Knife" container, every toolbox is focused on a specific operational domain.

Examples include:

* Platform Engineering
* Infrastructure Automation
* Kubernetes Operations
* Security Analysis
* Network Diagnostics
* Observability
* Cloud Automation
* Infrastructure as Code

All environments are managed through a unified Makefile that acts as the control plane for the platform.

---

# Available Toolboxes

| Toolbox     | Purpose                                         |
| ----------- | ----------------------------------------------- |
| Ubuntu      | Daily platform engineering environment          |
| Debian      | Stable Linux infrastructure environment         |
| Rocky Linux | Enterprise Linux / RHEL-compatible workflows    |
| Kali Linux  | Network diagnostics and security investigations |
| Alpine      | Lightweight container debugging                 |
| Python      | Infrastructure automation and cloud scripting   |
| Go          | Go development and automation                   |
| .NET        | .NET development environment                    |
| PowerShell  | Cross-platform PowerShell automation            |
| Terraform   | Infrastructure as Code                          |
| Kubernetes  | Cluster administration and GitOps tooling       |
| Monitoring  | Prometheus, Grafana and observability utilities |
| Security    | Trivy, Syft, Grype and SBOM generation          |
| OCI         | ORAS, Crane, Skopeo, Podman and Buildah         |
| AWS         | Cloud automation tooling                        |
| Ansible     | Configuration management and orchestration      |

---

# Quick Start

Create your local secrets files (both are git-ignored), then set real values:

```bash
cp .env.example .env
cp arcane/.env.example arcane/.env
```

Verify your environment:

```bash
make preflight
```

Build every toolbox:

```bash
make build
```

Display all available commands:

```bash
make help
```

Launch the Ubuntu engineering toolbox:

```bash
make ubuntu
```

Launch the Python automation toolbox:

```bash
make python
```

Launch the Kubernetes toolbox:

```bash
make kubernetes
```

---

# Toolbox Commands

## Interactive Toolboxes

```bash
make ubuntu
make debian
make rocky
make kali
make alpine
make python
make kubernetes
make monitoring-shell
make security
make oci
```

---

## Persistent Toolboxes

```bash
make python-up
make python-shell

make kali-up
make kali-shell

make rocky-up
make rocky-shell
```

---

# Infrastructure Automation

The Python toolbox includes a modern automation stack for infrastructure engineering.

Core libraries include:

* boto3
* botocore
* awscli-local
* requests
* httpx
* kubernetes
* pandas
* paramiko
* PyYAML
* jsonschema
* python-dotenv
* rich
* click

This environment is intended for:

* AWS automation
* LocalStack development
* Infrastructure scripting
* Kubernetes automation
* SSH automation
* API integration

---

# Kubernetes Operations

The Kubernetes toolbox provides a dedicated environment for cluster administration.

Typical workflows include:

* kubectl
* Helm
* cluster troubleshooting
* GitOps
* manifest validation
* deployment verification

---

# Monitoring & Observability

Built-in monitoring tooling supports:

* Prometheus
* Grafana
* Loki
* Alloy
* Node Exporter
* cAdvisor

The repository also contains complete monitoring configuration under:

```
monitoring/
```

---

# Security

The Security toolbox provides:

* Trivy
* Syft
* Grype

Typical workflows include:

* vulnerability scanning
* SBOM generation
* image analysis
* dependency inspection

---

# OCI & Container Operations

The OCI toolbox includes:

* ORAS
* Crane
* Podman
* Buildah
* Skopeo

This environment focuses on modern container registry operations beyond Docker.

---

# Incident Response

Network troubleshooting is built into the platform.

Run:

```bash
make triage TARGET=example.com

make triage TARGET=example.com PORT=8443
```

The workflow automatically performs layered diagnostics including:

* DNS
* Routing
* TCP
* TLS
* HTTP
* Path quality

The goal is to reduce Mean Time To Isolation (MTTI) before deeper troubleshooting begins.

---

# Platform Diagnostics

Dev Toolbox includes an internal diagnostics utility.

Run:

```bash
make doctor

make doctor-fix

make doctor-report
```

These workflows validate:

* Docker
* VM configuration
* system health
* platform readiness

---

# Continuous Integration

The repository includes automated validation through GitHub Actions.

Every change can be validated using:

```bash
make ci-local
```

Validation includes:

* Docker image builds
* Dockerfile linting
* ShellCheck
* Makefile validation
* Trivy security scanning

---

# Dynamic Toolbox Discovery

The Makefile automatically discovers every toolbox located under:

```
containers/*/Dockerfile
```

Adding a new toolbox is as simple as creating:

```
containers/new-toolbox/Dockerfile
```

No additional build logic is required.

---

# Repository Layout

```
.
├── bin/
│   ├── net-triage
│   └── vm-doctor
│
├── containers/
│   ├── ubuntu/
│   ├── debian/
│   ├── rocky/
│   ├── kali/
│   ├── alpine/
│   ├── python/
│   ├── terraform/
│   ├── kubernetes/
│   ├── monitoring/
│   ├── security/
│   ├── oci/
│   ├── ansible/
│   ├── powershell/
│   ├── go/
│   └── dotnet/
│
├── monitoring/
├── scripts/
├── tools/
├── .github/
├── Makefile
└── README.md
```

---

# Design Principles

The project follows several guiding principles.

### Reproducibility

Every environment is version-controlled and repeatable.

### Speed

Toolboxes launch in seconds.

### Isolation

Every workflow is containerized.

### Automation First

Manual setup should be eliminated wherever possible.

### Operational Readiness

Engineering environments should already exist before an incident begins.

### Modularity

Every toolbox has a clearly defined purpose and can evolve independently.

---

# Roadmap

## Phase 1

* Modernized engineering toolboxes
* Python automation environment
* Kubernetes toolbox
* OCI toolbox
* Monitoring toolbox
* Security toolbox

Complete

## Phase 2

* GitHub Actions
* Local CI
* Dynamic toolbox discovery
* Dockerfile linting
* Security scanning
* Versioning

Complete

## Phase 3

* Documentation
* Architecture diagrams
* Screenshots
* Usage guides
* Project branding

In Progress

---

# Final Thought

Dev Toolbox reflects a shift in modern infrastructure engineering.

Instead of installing tools manually on every workstation, engineering environments become disposable, reproducible, and immediately available.

The objective is simple:

> **Spend less time preparing to solve problems, and more time solving them.**

---

# Author

**Tim Heverin**

Senior Systems Engineer → Platform Engineering

Chicago, Illinois
