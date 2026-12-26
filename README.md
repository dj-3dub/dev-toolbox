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

Every toolbox is disposable, version-controlled, and reproducible. They keep tools off your workstation, but they are not a security boundary: see [Host access](#host-access).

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
| Rust        | Rust development; builds the tools in `tools/`  |
| .NET        | .NET development environment                    |
| PowerShell  | Cross-platform PowerShell automation            |
| Terraform   | Infrastructure as Code                          |
| Kubernetes  | Cluster administration and GitOps tooling       |
| Monitoring  | Prometheus, Grafana and observability utilities |
| Security    | Trivy, Syft, Grype and SBOM generation          |
| OCI         | ORAS, Crane, Skopeo, Podman and Buildah         |
| AWS         | AWS Emulator: local AWS APIs, with the AWS CLI  |
| Ansible     | Configuration management and orchestration      |

`make up-dev` also starts two web apps: [Arcane](#arcane), to manage Docker, and [Wireshark](#wireshark).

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

Start the development toolboxes in the background:

```bash
make up-dev
```

The first run builds every image it needs, so it can take a while. `make ps` lists what is running, and `make down` stops it all. Compose needs both `.env` files even for services that do not use them; if one is missing, it fails with an error such as `GRAFANA_ADMIN_PASSWORD is missing a value`.

To build every toolbox image, including those `make up-dev` does not start:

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

## Development Shells

These open a shell in a toolbox started by `make up-dev`:

```bash
make tf-shell       # Terraform, tflint, tfsec, infracost
make dotnet-shell
make aws-shell      # AWS CLI pointed at the AWS Emulator
```

These start their own container, so `make up-dev` is not needed:

```bash
make go-shell
make rust-shell     # runs as your user, so build output is not owned by root
```

If an older version of this repo left a root-owned `tools/target`, run `make clean-rust` once.

---

## Host Access

Some toolboxes can control the whole machine, so run only code you trust in them:

* Toolboxes started with `make ubuntu`, `make python`, `make kali-up` and the other interactive and persistent commands are privileged, and mount the host's filesystem (writable) and the Docker socket.
* Ubuntu, Debian, Rocky and Kali are also privileged when started by `make up-dev`, and mount the Docker socket.
* Arcane mounts the Docker socket.
* The other toolboxes started by `make up-dev` are not privileged. They mount this repository, and Terraform and Ansible can also read `~/.ssh` (Terraform `~/.aws` too).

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

# AWS Emulator

The AWS toolbox runs [AWS Emulator](https://github.com/aws/aws-emulator), so you can test against AWS APIs without an account. `make up-dev` starts it with the other toolboxes.

```bash
make aws-shell              # shell with the AWS CLI pointed at the emulator
aws s3 mb s3://demo         # creates a bucket in the emulator, not in AWS
```

To use it from the host, point your SDK or CLI at it, and unset any real credentials first:

```bash
unset AWS_ACCESS_KEY_ID AWS_SECRET_ACCESS_KEY AWS_SESSION_TOKEN AWS_PROFILE
export AWS_ENDPOINT_URL=https://127.0.0.1:9297
export AWS_SHARED_CREDENTIALS_FILE=~/.aws/emulator/9297/emulator_credentials
export AWS_CONFIG_FILE=~/.aws/emulator/9297/config
export AWS_CA_BUNDLE=~/.aws/emulator/9297/ca.pem
export AWS_EC2_METADATA_DISABLED=true AWS_DISABLE_HOST_PREFIX_INJECTION=true
export AWS_REGION=us-east-1 AWS_DEFAULT_REGION=us-east-1
```

* If `AWS_ENDPOINT_URL` is not set, your code calls real AWS.
* It is reachable at `127.0.0.1:9297` from the host and from host-network toolboxes (Ubuntu, Debian, Rocky, Kali started by `make up-dev`). Its certificate does not cover other names, so bridge-network toolboxes such as Python and Terraform cannot use `https://aws:9297`.
* Resources are kept in memory and are lost when the container stops. Each start creates new credentials.
* Do not use it to test IAM or other security controls, and keep real data out of it.
* Telemetry is turned off here; set `EMULATOR_TELEMETRY=on` in `.env` to enable it.
* Only the latest release gets security fixes. To upgrade, change `AWS_EMULATOR_VERSION` in `containers/aws/Dockerfile`.

---

# Web Apps

`make up-dev` starts both. They listen on this machine only by default.

| App | URL |
| --- | --- |
| Arcane | http://localhost:3552 |
| Wireshark | https://localhost:3011 (self-signed certificate) |

From another computer, use an SSH tunnel and then open the same URLs there:

```bash
ssh -L 3552:localhost:3552 -L 3011:localhost:3011 <user>@<host>
```

## Arcane

[Arcane](https://github.com/getarcaneapp/arcane) manages Docker from the browser. Whoever logs in controls Docker, and so the host.

* **First login:** the user is `arcane`. Its generated password is printed by the command below, and Arcane asks you to change it.

  ```bash
  docker cp arcane:/app/data/initial-admin-password - | tar -xO
  ```

* **Forgotten password:**

  ```bash
  docker exec -it -e ARCANE_ALLOW_CLI_PASSWORD_RESET=true arcane ./arcane admin reset-password
  ```

* **Network access:** to open it to a trusted network, set `BIND_ARCANE=0.0.0.0` in `.env` and run `make up-arcane`. The connection is plain HTTP.
* **Encryption key:** set `ARCANE_ENCRYPTION_KEY` in `arcane/.env` once. If it changes, credentials saved in Arcane can no longer be read.
* Arcane can delete the toolbox containers and images. `make up-dev` brings them back, rebuilding images if needed.

## Wireshark

Wireshark runs as a web desktop and can capture the host's traffic. It has no login by default. Before changing `WIRESHARK_ADDR` in `.env` to open it to a network, set `WIRESHARK_PASSWORD` (the user is `wireshark`).

Starting it may change `containers/wireshark/config/.bashrc`, which git tracks. `git restore` that file rather than committing it.

---

# Ansible

The Ansible toolbox sets up Ubuntu and RHEL-family hosts: base packages, SSH hardening and fail2ban, developer tools, Docker, and monitoring agents (Zabbix on Ubuntu only).

Edit `containers/ansible/inventory/hosts.ini` first, then preview the changes before applying them:

```bash
docker exec -it dev-ansible bash
cd containers/ansible
ansible all -m ping
ansible-playbook playbooks/bootstrap.yml --check --diff --limit <host>
ansible-playbook playbooks/bootstrap.yml --limit <host>
```

The playbook turns off SSH login as root, so make sure another user with sudo can log in first. Password login stays on unless you set `ssh_disable_password_auth: true`.

Add `--ask-become-pass` if sudo needs a password on the host. On a new host, `--check` can fail at steps that depend on a package or repository it has not installed yet.

---

# Monitoring & Observability

Built-in monitoring tooling supports:

* Prometheus — metrics and alert rules
* Alertmanager — alert routing
* Grafana — dashboards (Node Exporter, cAdvisor, VM Doctor) and alert views
* Loki + Alloy — Docker container logs (`job="docker"`) and the host's systemd journal (`job="systemd-journal"`, labelled by `unit` and `level`)
* Node Exporter — host metrics, plus vm-doctor's health metrics
* cAdvisor — container metrics

```bash
make up-mon             # start the stack
make monitoring-check   # validate every config and run the alert rule tests
make mon-reload         # apply config/rule edits without restarting
```

| UI | URL |
| --- | --- |
| Grafana | http://localhost:3000 |
| Prometheus | http://localhost:9091 |
| Alertmanager | http://localhost:9093 |

Prometheus, Alertmanager and Loki have no login, so they listen on this machine only. From another computer, use Grafana (which queries all three) or an SSH tunnel, for example `ssh -L 9091:localhost:9091 <host>`. To open them to a trusted network, set `MONITORING_BIND=0.0.0.0` in `.env`.

Loki keeps logs for 30 days (`retention_period` in `monitoring/loki/loki.yml`).

Prometheus also scrapes Alertmanager, Loki, Alloy, Grafana and itself, so a broken component raises an alert instead of leaving a silent gap.

## Alerts

Rules live in `monitoring/prometheus/rules/`, with unit tests in `monitoring/prometheus/tests/` (run in CI).

| Alert | Severity | Fires when |
| --- | --- | --- |
| TargetDown | critical | a scrape target is unreachable for 5m |
| HostDiskAlmostFull | critical | a writable filesystem has < 10% free for 5m |
| HostDiskFillingUp | warning | < 25% free and the 6h trend fills it within 24h |
| HostMemoryLow | warning | < 10% memory available for 10m |
| HostOomKill | warning | the kernel OOM-killed a process |
| HostHighLoad | warning | 15m load > 2x CPU count for 30m |
| ContainerOomKilled | warning | a container was OOM-killed |
| VMDoctorFailFinding | warning | vm-doctor reported a FAIL finding |
| VMDoctorHealthScoreLow | warning | vm-doctor health score < 60 |
| VMDoctorRunMissed | warning | no vm-doctor run for 50h |
| VMDoctorCheckTimedOut | info | a vm-doctor check timed out |
| Prometheus/Alertmanager config, rule and notification failures | warning | the alerting pipeline itself is broken |

Out of the box, alerts are visible in Alertmanager and Grafana but not sent anywhere. To be notified, add an integration (webhook, ntfy, email, Slack, …) to the `default` receiver in `monitoring/alertmanager/alertmanager.yml`; the file has an example. Keep secrets in files outside git (`*_file:` settings), not in the YAML.

`VMDoctorRunMissed` also fires on hosts where vm-doctor only runs by hand (`make doctor-run`); use `make doctor-install-timer` there, or silence it in Alertmanager.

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
* HTTP/HTTPS (on web ports; force with `--http https`)
* Path quality (MTR)

For a TLS certificate check, use `bin/net-triage-legacy <host> [port]` until it is ported.

The goal is to reduce Mean Time To Isolation (MTTI) before deeper troubleshooting begins.

---

# Platform Diagnostics

Dev Toolbox includes an internal diagnostics utility.

Run:

```bash
make doctor                 # run checks, write reports to reports-rust/

make doctor-report          # open the newest text report

make doctor-diff HOST=web01 # compare the two newest reports for a host

make doctor-legacy-fix      # safe cleanup (Python version, until ported)
```

Every check has a timeout (`vm-doctor --timeout`, default 60s), so a hung command is reported instead of stalling the run.

## Health metrics in Grafana

`make doctor-run` also writes Prometheus metrics to `monitoring/node-exporter/textfile/vm_doctor.prom`. With the monitoring stack up (`make up-mon`), node-exporter collects them and the **VM Doctor** dashboard in Grafana shows:

* health score, now and over time
* WARN/FAIL counts and the current findings
* collection commands that failed or timed out
* time since the last run

To monitor any other host that runs node-exporter, install the binary and a daily systemd timer on it:

```bash
make doctor-install-timer
```

The timer writes to `/var/lib/prometheus/node-exporter/vm_doctor.prom` (the Debian/Ubuntu package's textfile directory). If your node-exporter uses another `--collector.textfile.directory`, change `TEXTFILE_DIR` with `systemctl edit vm-doctor.service`.

Metrics: `vm_doctor_health_score`, `vm_doctor_findings{severity}`, `vm_doctor_finding_severity{category,name}` (0=pass … 3=fail), `vm_doctor_check_exit_code{group,check}` (124 = timed out), `vm_doctor_last_run_timestamp_seconds`, `vm_doctor_run_duration_seconds`, `vm_doctor_info`. Every series carries a `target` label.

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
* ShellCheck and yamllint
* Makefile validation
* Rust formatting, Clippy, and tests
* Trivy security scanning

---

# Rust Tools

`vm-doctor` and `net-triage` live in one Cargo workspace under `tools/`, with shared code in `tools/toolbox-core` (command execution with timeouts).

```bash
make tools-check   # fmt, Clippy, and tests for every tool
make tools-dist    # static x86_64 musl binaries + SHA256SUMS in dist/
```

The static binaries run on any x86_64 Linux host, with no dependencies, so they can be copied straight onto a VM.

Pushing a `tools-v<version>` tag that matches `version` in `tools/Cargo.toml` publishes them as a GitHub release:

```bash
git tag tools-v0.2.0 && git push origin tools-v0.2.0
```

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
├── arcane/                  # Arcane settings, and a standalone Compose file
├── bin/
│   ├── net-triage-legacy
│   └── vm-doctor            # legacy Python wrapper (--fix)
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
│   ├── rust/
│   ├── dotnet/
│   ├── aws/
│   └── wireshark/           # command-line capture tools, plus the web app's settings
│
├── monitoring/
├── scripts/
├── tools/                   # Rust workspace
│   ├── toolbox-core/        # shared library
│   ├── vm-doctor-rs/
│   └── net-triage-rs/
├── .github/
├── docker-compose.yml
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

### Containerization

Every workflow runs in a container, so tools and their dependencies stay off the host.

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
