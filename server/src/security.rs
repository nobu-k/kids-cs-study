//! Request filtering for the local server.
//!
//! The server executes code, so it must only be usable from the student's own
//! browser tab:
//!
//! * the `Host` header must be a loopback name, which defeats DNS rebinding;
//! * API requests must be same-origin (`Origin` and `Sec-Fetch-Site` headers),
//!   so other web sites the student visits cannot call the API;
//! * API requests must carry the per-session access token, like Jupyter.

use std::sync::Arc;

use axum::Json;
use axum::extract::{Request, State};
use axum::http::{HeaderMap, StatusCode, header};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};

/// Who may use the server.
#[derive(Debug, Clone)]
pub struct AccessPolicy {
    token: String,
    allowed_hosts: Vec<String>,
}

impl AccessPolicy {
    /// `localhost`, `127.0.0.1` and `[::1]` are always allowed as host names;
    /// `extra_hosts` adds more (compared case-insensitively, without port).
    pub fn new(token: impl Into<String>, extra_hosts: impl IntoIterator<Item = String>) -> Self {
        let mut allowed_hosts = vec![
            "localhost".to_owned(),
            "127.0.0.1".to_owned(),
            "[::1]".to_owned(),
        ];
        allowed_hosts.extend(
            extra_hosts
                .into_iter()
                .map(|host| host.to_ascii_lowercase()),
        );
        Self {
            token: token.into(),
            allowed_hosts,
        }
    }

    /// Whether a `Host` header value (with or without port) is acceptable.
    pub fn is_allowed_host(&self, host: &str) -> bool {
        let name = strip_port(host).to_ascii_lowercase();
        self.allowed_hosts.contains(&name)
    }

    /// Whether `presented` is the access token.
    pub fn is_valid_token(&self, presented: &str) -> bool {
        constant_time_eq(presented.as_bytes(), self.token.as_bytes())
    }
}

/// Removes the `:port` suffix from a `Host` header value.
pub fn strip_port(host: &str) -> &str {
    if host.starts_with('[') {
        return match host.find(']') {
            Some(end) => &host[..=end],
            None => host,
        };
    }
    match host.rsplit_once(':') {
        Some((name, port)) if !port.is_empty() && port.bytes().all(|b| b.is_ascii_digit()) => name,
        _ => host,
    }
}

fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    a.len() == b.len() && a.iter().zip(b).fold(0u8, |acc, (x, y)| acc | (x ^ y)) == 0
}

fn header_value<'a>(headers: &'a HeaderMap, name: &str) -> Option<&'a str> {
    headers.get(name).and_then(|value| value.to_str().ok())
}

/// A JSON error response: `{"error": message}`.
pub fn json_error(status: StatusCode, message: &str) -> Response {
    (status, Json(serde_json::json!({ "error": message }))).into_response()
}

/// Middleware: rejects requests whose `Host` is not an allowed (loopback) name.
pub async fn require_allowed_host(
    State(policy): State<Arc<AccessPolicy>>,
    request: Request,
    next: Next,
) -> Response {
    let host = header_value(request.headers(), header::HOST.as_str()).or_else(|| {
        request
            .uri()
            .authority()
            .map(|authority| authority.as_str())
    });
    match host {
        Some(host) if policy.is_allowed_host(host) => next.run(request).await,
        _ => json_error(
            StatusCode::FORBIDDEN,
            "this server only accepts requests for http://localhost",
        ),
    }
}

/// Middleware for `/api`: rejects cross-origin requests and requests without
/// the access token.
pub async fn require_api_access(
    State(policy): State<Arc<AccessPolicy>>,
    request: Request,
    next: Next,
) -> Response {
    let headers = request.headers();
    if let Some(site) = header_value(headers, "sec-fetch-site")
        && site != "same-origin"
        && site != "none"
    {
        return json_error(StatusCode::FORBIDDEN, "cross-site requests are not allowed");
    }
    if let Some(origin) = header_value(headers, header::ORIGIN.as_str()) {
        let host = header_value(headers, header::HOST.as_str()).unwrap_or_default();
        let same_origin = origin
            .strip_prefix("http://")
            .or_else(|| origin.strip_prefix("https://"))
            .is_some_and(|authority| !host.is_empty() && authority.eq_ignore_ascii_case(host));
        if !same_origin {
            return json_error(
                StatusCode::FORBIDDEN,
                "cross-origin requests are not allowed",
            );
        }
    }
    let token = header_value(headers, header::AUTHORIZATION.as_str())
        .and_then(|value| value.strip_prefix("Bearer "));
    match token {
        Some(token) if policy.is_valid_token(token) => next.run(request).await,
        _ => json_error(StatusCode::UNAUTHORIZED, "missing or invalid access token"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strips_ports() {
        assert_eq!(strip_port("localhost:8080"), "localhost");
        assert_eq!(strip_port("localhost"), "localhost");
        assert_eq!(strip_port("127.0.0.1:1"), "127.0.0.1");
        assert_eq!(strip_port("[::1]:8080"), "[::1]");
        assert_eq!(strip_port("[::1]"), "[::1]");
        assert_eq!(strip_port("example.com:"), "example.com:");
    }

    #[test]
    fn allows_only_loopback_hosts_by_default() {
        let policy = AccessPolicy::new("token", Vec::new());
        assert!(policy.is_allowed_host("localhost:8080"));
        assert!(policy.is_allowed_host("LocalHost:8080"));
        assert!(policy.is_allowed_host("127.0.0.1:8080"));
        assert!(policy.is_allowed_host("[::1]:8080"));
        assert!(!policy.is_allowed_host("attacker.example"));
        assert!(!policy.is_allowed_host("localhost.attacker.example:8080"));
        assert!(!policy.is_allowed_host("127.0.0.2:8080"));
        assert!(!policy.is_allowed_host(""));
    }

    #[test]
    fn accepts_extra_hosts() {
        let policy = AccessPolicy::new("token", vec!["Lab-PC".to_owned()]);
        assert!(policy.is_allowed_host("lab-pc:8080"));
    }

    #[test]
    fn checks_tokens() {
        let policy = AccessPolicy::new("secret", Vec::new());
        assert!(policy.is_valid_token("secret"));
        assert!(!policy.is_valid_token("secreT"));
        assert!(!policy.is_valid_token("secret2"));
        assert!(!policy.is_valid_token(""));
    }
}
