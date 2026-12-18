//! HTTP routes of the local server.
//!
//! * `/` and everything else: the static web site (identical to the pure web
//!   version).
//! * `GET /api/capabilities`: which extra languages this server can run.
//! * `POST /api/run`: compile and run a program.
//!
//! The front end calls `/api/capabilities` on start-up. Static hosting answers
//! 404, so the same front end runs in "web" mode there and in "local" mode here.

use std::path::PathBuf;
use std::sync::Arc;

use axum::extract::{DefaultBodyLimit, State};
use axum::http::{HeaderValue, StatusCode, header};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router, middleware};
use serde::{Deserialize, Serialize};
use tokio::sync::Semaphore;
use tower_http::services::ServeDir;
use tower_http::set_header::SetResponseHeaderLayer;

use crate::rust_runner::RustRunner;
use crate::security::{self, AccessPolicy, json_error};

/// Largest accepted API request body.
const MAX_REQUEST_BYTES: usize = 512 * 1024;

/// Configuration of [`router`].
pub struct AppConfig {
    /// Directory with the built web site (`bazel build //web:site`).
    pub site_dir: PathBuf,
    /// Serve only the static site, like the pure web version (no `/api`).
    pub static_only: bool,
    pub policy: AccessPolicy,
    /// Rust support, if a working `rustc` was found.
    pub rust: Option<RustRunner>,
    /// How many programs may be compiled or run at the same time.
    pub max_concurrent_runs: usize,
}

struct AppState {
    rust: Option<RustRunner>,
    runs: Semaphore,
}

/// Body of `GET /api/capabilities`.
#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Capabilities {
    /// Always `"local"`.
    pub mode: String,
    /// Languages run by this server (in addition to Python, which runs in the browser).
    pub languages: Vec<LanguageInfo>,
}

#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LanguageInfo {
    pub id: String,
    pub name: String,
    pub version: String,
}

/// Body of `POST /api/run`.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RunRequest {
    pub language: String,
    pub code: String,
    #[serde(default)]
    pub stdin: String,
}

/// Builds the HTTP router.
pub fn router(config: AppConfig) -> Router {
    let policy = Arc::new(config.policy);
    let mut router = Router::new();
    if !config.static_only {
        let state = Arc::new(AppState {
            rust: config.rust,
            runs: Semaphore::new(config.max_concurrent_runs.max(1)),
        });
        let api = Router::new()
            .route("/capabilities", get(capabilities))
            .route("/run", post(run))
            .fallback(|| async { json_error(StatusCode::NOT_FOUND, "no such API endpoint") })
            .layer(DefaultBodyLimit::max(MAX_REQUEST_BYTES))
            .layer(middleware::from_fn_with_state(
                policy.clone(),
                security::require_api_access,
            ))
            .with_state(state);
        router = router.nest("/api", api);
    }
    let site = ServeDir::new(&config.site_dir).append_index_html_on_directories(true);
    router
        .fallback_service(site)
        .layer(SetResponseHeaderLayer::overriding(
            header::X_CONTENT_TYPE_OPTIONS,
            HeaderValue::from_static("nosniff"),
        ))
        .layer(SetResponseHeaderLayer::overriding(
            header::REFERRER_POLICY,
            HeaderValue::from_static("no-referrer"),
        ))
        .layer(SetResponseHeaderLayer::if_not_present(
            header::CACHE_CONTROL,
            HeaderValue::from_static("no-cache"),
        ))
        .layer(middleware::from_fn_with_state(
            policy,
            security::require_allowed_host,
        ))
}

async fn capabilities(State(state): State<Arc<AppState>>) -> Json<Capabilities> {
    let mut languages = Vec::new();
    if let Some(rust) = &state.rust {
        languages.push(LanguageInfo {
            id: "rust".to_owned(),
            name: "Rust".to_owned(),
            version: rust.version().to_owned(),
        });
    }
    Json(Capabilities {
        mode: "local".to_owned(),
        languages,
    })
}

async fn run(State(state): State<Arc<AppState>>, Json(request): Json<RunRequest>) -> Response {
    match request.language.as_str() {
        "rust" => {
            let Some(rust) = &state.rust else {
                return json_error(
                    StatusCode::BAD_REQUEST,
                    "Rust is not available: rustc was not found on the server",
                );
            };
            let Ok(_permit) = state.runs.acquire().await else {
                return json_error(
                    StatusCode::SERVICE_UNAVAILABLE,
                    "the server is shutting down",
                );
            };
            match rust.run(&request.code, &request.stdin).await {
                Ok(outcome) => Json(outcome).into_response(),
                Err(error) => {
                    eprintln!("error: running Rust code failed: {error:#}");
                    json_error(StatusCode::INTERNAL_SERVER_ERROR, &format!("{error:#}"))
                }
            }
        }
        other => json_error(
            StatusCode::BAD_REQUEST,
            &format!("unsupported language: {other}"),
        ),
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use axum::body::Body;
    use axum::http::Request;
    use http_body_util::BodyExt;
    use tower::ServiceExt;

    use super::*;

    const TOKEN: &str = "secret-token";

    fn site() -> tempfile::TempDir {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("index.html"), "<h1>cs-study</h1>").unwrap();
        dir
    }

    fn app(site: &Path, static_only: bool) -> Router {
        router(AppConfig {
            site_dir: site.to_path_buf(),
            static_only,
            policy: AccessPolicy::new(TOKEN, Vec::new()),
            rust: None,
            max_concurrent_runs: 1,
        })
    }

    fn get(uri: &str) -> axum::http::request::Builder {
        Request::get(uri).header(header::HOST, "localhost:8080")
    }

    fn post_run(body: &str) -> Request<Body> {
        Request::post("/api/run")
            .header(header::HOST, "localhost:8080")
            .header(header::AUTHORIZATION, format!("Bearer {TOKEN}"))
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(body.to_owned()))
            .unwrap()
    }

    async fn send(app: Router, request: Request<Body>) -> (StatusCode, String) {
        let response = app.oneshot(request).await.unwrap();
        let status = response.status();
        let body = response.into_body().collect().await.unwrap().to_bytes();
        (status, String::from_utf8_lossy(&body).into_owned())
    }

    #[tokio::test]
    async fn serves_the_site() {
        let site = site();
        let (status, body) = send(
            app(site.path(), false),
            get("/").body(Body::empty()).unwrap(),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert!(body.contains("cs-study"), "{body}");
    }

    #[tokio::test]
    async fn rejects_foreign_hosts() {
        let site = site();
        let request = Request::get("/")
            .header(header::HOST, "attacker.example")
            .body(Body::empty())
            .unwrap();
        let (status, _) = send(app(site.path(), false), request).await;
        assert_eq!(status, StatusCode::FORBIDDEN);
    }

    #[tokio::test]
    async fn api_requires_the_token() {
        let site = site();
        let (status, _) = send(
            app(site.path(), false),
            get("/api/capabilities").body(Body::empty()).unwrap(),
        )
        .await;
        assert_eq!(status, StatusCode::UNAUTHORIZED);

        let request = get("/api/capabilities")
            .header(header::AUTHORIZATION, "Bearer wrong")
            .body(Body::empty())
            .unwrap();
        let (status, _) = send(app(site.path(), false), request).await;
        assert_eq!(status, StatusCode::UNAUTHORIZED);
    }

    #[tokio::test]
    async fn reports_capabilities() {
        let site = site();
        let request = get("/api/capabilities")
            .header(header::AUTHORIZATION, format!("Bearer {TOKEN}"))
            .body(Body::empty())
            .unwrap();
        let (status, body) = send(app(site.path(), false), request).await;
        assert_eq!(status, StatusCode::OK, "{body}");
        let capabilities: Capabilities = serde_json::from_str(&body).unwrap();
        assert_eq!(
            capabilities,
            Capabilities {
                mode: "local".to_owned(),
                languages: Vec::new()
            }
        );
    }

    #[tokio::test]
    async fn rejects_cross_origin_requests() {
        let site = site();
        let request = |origin: &str| {
            get("/api/capabilities")
                .header(header::AUTHORIZATION, format!("Bearer {TOKEN}"))
                .header(header::ORIGIN, origin)
                .body(Body::empty())
                .unwrap()
        };
        let (status, _) = send(app(site.path(), false), request("http://attacker.example")).await;
        assert_eq!(status, StatusCode::FORBIDDEN);
        let (status, _) = send(app(site.path(), false), request("null")).await;
        assert_eq!(status, StatusCode::FORBIDDEN);
        let (status, _) = send(app(site.path(), false), request("http://localhost:8080")).await;
        assert_eq!(status, StatusCode::OK);
    }

    #[tokio::test]
    async fn rejects_cross_site_fetches() {
        let site = site();
        let request = get("/api/capabilities")
            .header(header::AUTHORIZATION, format!("Bearer {TOKEN}"))
            .header("sec-fetch-site", "cross-site")
            .body(Body::empty())
            .unwrap();
        let (status, _) = send(app(site.path(), false), request).await;
        assert_eq!(status, StatusCode::FORBIDDEN);
    }

    #[tokio::test]
    async fn static_only_mode_has_no_api() {
        let site = site();
        let request = get("/api/capabilities")
            .header(header::AUTHORIZATION, format!("Bearer {TOKEN}"))
            .body(Body::empty())
            .unwrap();
        let (status, _) = send(app(site.path(), true), request).await;
        assert_eq!(status, StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn rejects_unsupported_languages() {
        let site = site();
        let (status, body) = send(
            app(site.path(), false),
            post_run(r#"{"language": "cobol", "code": ""}"#),
        )
        .await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert!(body.contains("unsupported language"), "{body}");
    }

    #[tokio::test]
    async fn reports_a_missing_rust_toolchain() {
        let site = site();
        let (status, body) = send(
            app(site.path(), false),
            post_run(r#"{"language": "rust", "code": "fn main() {}"}"#),
        )
        .await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert!(body.contains("rustc was not found"), "{body}");
    }
}
