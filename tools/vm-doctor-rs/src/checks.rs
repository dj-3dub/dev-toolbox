use crate::{executor::Executor, models::CommandResult};
use anyhow::Result;
use std::collections::BTreeMap;

pub const SYSTEM_CHECKS: &[(&str, &str)] = &[
    ("date", "date"),
    ("uptime", "uptime"),
    ("cpu_count", "nproc"),
    ("loadavg", "cat /proc/loadavg"),
    ("os_release", "cat /etc/os-release 2>/dev/null || true"),
    ("df", "df -hT"),
    ("lsblk", "lsblk -f"),
    ("free", "free -h"),
    (
        "swap",
        "/usr/sbin/swapon --show 2>/dev/null || /sbin/swapon --show 2>/dev/null || cat /proc/swaps || true",
    ),
    ("top_mem", "ps aux --sort=-%mem | head -25"),
    ("top_cpu", "ps aux --sort=-%cpu | head -25"),
    (
        "du_root",
        "sudo -n du -xh / --max-depth=1 2>/dev/null | sort -h || true",
    ),
    (
        "du_var",
        "sudo -n du -xh /var --max-depth=2 2>/dev/null | sort -h | tail -80 || true",
    ),
    (
        "big_files",
        "sudo -n find / -maxdepth 0 >/dev/null || exit 1; sudo -n find / -xdev -type f -size +500M -printf '%10s  %p\\n' 2>/dev/null | sort -n | tail -60 || true",
    ),
    (
        "journal_usage",
        "sudo -n journalctl --disk-usage 2>/dev/null || journalctl --disk-usage 2>/dev/null || true",
    ),
    (
        "log_sizes",
        "sudo -n du -sh /var/log/* 2>/dev/null | sort -h | tail -40 || true",
    ),
    (
        "pkg_cache",
        "sudo -n du -sh /var/cache/apt/archives 2>/dev/null || sudo -n du -sh /var/cache/dnf 2>/dev/null || true",
    ),
    (
        "pkg_autoremove_dry",
        "if command -v apt-get >/dev/null 2>&1; then \
             LC_ALL=C apt-get -s autoremove --purge; \
         elif command -v dnf >/dev/null 2>&1; then \
             sudo -n dnf repoquery -q --unneeded; \
         else \
             echo 'no supported package manager' >&2; exit 1; \
         fi",
    ),
    (
        "largest_pkgs",
        "(dpkg-query -Wf '${Installed-Size}\\t${Package}\\n' 2>/dev/null || rpm -qa --queryformat '%{SIZE}\\t%{NAME}\\n' 2>/dev/null) | sort -n | tail -60 || true",
    ),
    (
        "recent_pkgs",
        "(grep -E 'install |upgrade ' /var/log/dpkg.log 2>/dev/null || sudo -n dnf history list 2>/dev/null) | head -120 || true",
    ),
    (
        "running_services",
        "systemctl --type=service --state=running --no-pager 2>/dev/null | sed -n '1,220p' || true",
    ),
    (
        "failed_services",
        "systemctl --failed --type=service --no-pager",
    ),
    (
        "package_updates",
        "if command -v apt-get >/dev/null 2>&1; then \
             apt list --upgradable 2>/dev/null | sed '1d'; \
         elif command -v dnf >/dev/null 2>&1; then \
             dnf check-update -q 2>/dev/null || true; \
         fi",
    ),
];

pub const DOCKER_CHECKS: &[(&str, &str)] = &[
    (
        "docker_ps",
        "docker ps -a --format 'table {{.Names}}\\t{{.Status}}\\t{{.Image}}'",
    ),
    ("docker_df", "docker system df -v"),
    (
        "docker_exited",
        "docker ps -a --filter status=exited --format 'table {{.Names}}\\t{{.Status}}\\t{{.Image}}'",
    ),
    (
        "docker_dangling_images",
        "docker images -f dangling=true --format 'table {{.Repository}}\\t{{.Tag}}\\t{{.ID}}\\t{{.Size}}'",
    ),
    ("docker_dangling_vols", "docker volume ls -f dangling=true"),
];

pub fn collect(
    executor: &Executor,
    definitions: &[(&str, &str)],
) -> Result<BTreeMap<String, CommandResult>> {
    let mut results = BTreeMap::new();

    for (name, command) in definitions {
        println!("Checking {name}...");
        results.insert((*name).to_string(), executor.run(command)?);
    }

    Ok(results)
}
