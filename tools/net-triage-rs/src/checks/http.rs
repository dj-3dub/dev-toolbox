use crate::{
    cli::HttpScheme,
    models::{CheckResult, Status},
};
use std::{
    net::Ipv6Addr,
    time::{Duration, Instant},
};

/// Resolve the scheme to probe for a port, or `None` when the HTTP check
/// should be skipped (non-web port in `auto` mode, or explicitly disabled).
fn resolve_scheme(port: u16, requested: HttpScheme) -> Option<&'static str> {
    match requested {
        HttpScheme::Http => Some("http"),
        HttpScheme::Https => Some("https"),
        HttpScheme::None => None,
        HttpScheme::Auto => match port {
            443 | 8443 => Some("https"),
            80 | 8000 | 8080 => Some("http"),
            _ => None,
        },
    }
}

/// Build the probe URL, omitting default ports and bracketing IPv6 literals.
fn build_url(target: &str, port: u16, scheme: &str) -> String {
    let host = if target.parse::<Ipv6Addr>().is_ok() {
        format!("[{target}]")
    } else {
        target.to_string()
    };

    let default_port = matches!((scheme, port), ("https", 443) | ("http", 80));

    if default_port {
        format!("{scheme}://{host}")
    } else {
        format!("{scheme}://{host}:{port}")
    }
}

pub async fn check_http(
    target: &str,
    port: u16,
    requested: HttpScheme,
    check_timeout: Duration,
) -> CheckResult {
    let started = Instant::now();

    let Some(scheme) = resolve_scheme(port, requested) else {
        let message = if requested == HttpScheme::None {
            "HTTP check disabled".to_string()
        } else {
            format!("Port {port} is not a known HTTP port; use --http http|https to force")
        };

        return CheckResult {
            check: "http".into(),
            status: Status::Skip,
            duration_ms: 0,
            message,
        };
    };

    let url = build_url(target, port, scheme);

    let client = match reqwest::Client::builder()
        .timeout(check_timeout)
        .redirect(reqwest::redirect::Policy::limited(5))
        .build()
    {
        Ok(client) => client,

        Err(error) => {
            return CheckResult {
                check: "http".into(),
                status: Status::Fail,
                duration_ms: started.elapsed().as_millis(),
                message: error.to_string(),
            };
        }
    };

    match client.head(&url).send().await {
        Ok(response) => {
            let status = response.status();

            CheckResult {
                check: "http".into(),
                status: if status.is_success() || status.is_redirection() {
                    Status::Pass
                } else {
                    Status::Warn
                },
                duration_ms: started.elapsed().as_millis(),
                message: format!("{url} returned {status}"),
            }
        }

        Err(error) => CheckResult {
            check: "http".into(),
            status: Status::Fail,
            duration_ms: started.elapsed().as_millis(),
            message: format!("{url}: {error}"),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn auto_skips_non_http_ports() {
        assert_eq!(resolve_scheme(22, HttpScheme::Auto), None);
        assert_eq!(resolve_scheme(5432, HttpScheme::Auto), None);
    }

    #[test]
    fn auto_picks_scheme_for_web_ports() {
        assert_eq!(resolve_scheme(443, HttpScheme::Auto), Some("https"));
        assert_eq!(resolve_scheme(8443, HttpScheme::Auto), Some("https"));
        assert_eq!(resolve_scheme(80, HttpScheme::Auto), Some("http"));
        assert_eq!(resolve_scheme(8080, HttpScheme::Auto), Some("http"));
    }

    #[test]
    fn explicit_scheme_overrides_port() {
        assert_eq!(resolve_scheme(22, HttpScheme::Https), Some("https"));
        assert_eq!(resolve_scheme(443, HttpScheme::Http), Some("http"));
        assert_eq!(resolve_scheme(443, HttpScheme::None), None);
    }

    #[test]
    fn url_omits_default_ports() {
        assert_eq!(
            build_url("example.com", 443, "https"),
            "https://example.com"
        );
        assert_eq!(build_url("example.com", 80, "http"), "http://example.com");
        assert_eq!(
            build_url("example.com", 8443, "https"),
            "https://example.com:8443"
        );
        assert_eq!(
            build_url("example.com", 443, "http"),
            "http://example.com:443"
        );
    }

    #[test]
    fn url_brackets_ipv6_literals() {
        assert_eq!(build_url("::1", 8080, "http"), "http://[::1]:8080");
        assert_eq!(build_url("10.0.0.1", 443, "https"), "https://10.0.0.1");
    }
}
