//! End-to-end checks against a running cs-study server.
//!
//! Used by tests that start the server binary directly (//server:local_e2e_test)
//! or inside the container image (//docker:image_e2e_test). The HTTP client is
//! deliberately minimal (HTTP/1.1 over plain TCP, `Connection: close`).

use std::io::{Read, Write};
use std::net::TcpStream;
use std::time::{Duration, Instant};

use anyhow::{Context, Result, bail, ensure};
use serde_json::{Value, json};

/// A complete HTTP response.
#[derive(Debug)]
pub struct Response {
    pub status: u16,
    pub headers: Vec<(String, String)>,
    pub body: Vec<u8>,
}

impl Response {
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(key, _)| key.eq_ignore_ascii_case(name))
            .map(|(_, value)| value.as_str())
    }

    pub fn text(&self) -> String {
        String::from_utf8_lossy(&self.body).into_owned()
    }

    pub fn json(&self) -> Result<Value> {
        serde_json::from_slice(&self.body)
            .with_context(|| format!("response is not JSON: {}", self.text()))
    }
}

/// Sends one request to `address` (`host:port`) and reads the whole response.
/// A `Host` header equal to `address` is added unless one is given.
pub fn send(
    address: &str,
    method: &str,
    path: &str,
    headers: &[(&str, &str)],
    body: Option<&str>,
) -> Result<Response> {
    let mut stream =
        TcpStream::connect(address).with_context(|| format!("failed to connect to {address}"))?;
    stream.set_read_timeout(Some(Duration::from_secs(120)))?;
    let mut request = format!("{method} {path} HTTP/1.1\r\nConnection: close\r\n");
    if !headers
        .iter()
        .any(|(name, _)| name.eq_ignore_ascii_case("host"))
    {
        request.push_str(&format!("Host: {address}\r\n"));
    }
    for (name, value) in headers {
        request.push_str(&format!("{name}: {value}\r\n"));
    }
    if let Some(body) = body {
        request.push_str(&format!(
            "Content-Type: application/json\r\nContent-Length: {}\r\n",
            body.len()
        ));
    }
    request.push_str("\r\n");
    if let Some(body) = body {
        request.push_str(body);
    }
    stream.write_all(request.as_bytes())?;
    let mut raw = Vec::new();
    stream.read_to_end(&mut raw)?;
    parse_response(&raw).with_context(|| format!("{method} {path}"))
}

fn parse_response(raw: &[u8]) -> Result<Response> {
    let head_end = find(raw, b"\r\n\r\n").context("malformed HTTP response: no end of headers")?;
    let head = std::str::from_utf8(&raw[..head_end]).context("response headers are not UTF-8")?;
    let mut lines = head.split("\r\n");
    let status_line = lines.next().unwrap_or_default();
    let status = status_line
        .split_whitespace()
        .nth(1)
        .and_then(|code| code.parse().ok())
        .with_context(|| format!("malformed status line {status_line:?}"))?;
    let headers: Vec<(String, String)> = lines
        .filter_map(|line| line.split_once(':'))
        .map(|(name, value)| (name.trim().to_owned(), value.trim().to_owned()))
        .collect();
    let mut body = raw[head_end + 4..].to_vec();
    let chunked = headers.iter().any(|(name, value)| {
        name.eq_ignore_ascii_case("transfer-encoding") && value.eq_ignore_ascii_case("chunked")
    });
    if chunked {
        body = decode_chunked(&body)?;
    }
    Ok(Response {
        status,
        headers,
        body,
    })
}

fn decode_chunked(mut data: &[u8]) -> Result<Vec<u8>> {
    let mut decoded = Vec::new();
    loop {
        let line_end = find(data, b"\r\n").context("malformed chunk header")?;
        let size_text = std::str::from_utf8(&data[..line_end])?;
        let size_text = size_text.split(';').next().unwrap_or_default().trim();
        let size = usize::from_str_radix(size_text, 16)
            .with_context(|| format!("malformed chunk size {size_text:?}"))?;
        data = &data[line_end + 2..];
        if size == 0 {
            return Ok(decoded);
        }
        ensure!(data.len() >= size + 2, "truncated chunk");
        decoded.extend_from_slice(&data[..size]);
        data = &data[size + 2..];
    }
}

fn find(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack
        .windows(needle.len())
        .position(|window| window == needle)
}

/// Polls `GET /` until the server answers or `timeout` expires.
pub fn wait_until_ready(address: &str, timeout: Duration) -> Result<()> {
    let deadline = Instant::now() + timeout;
    loop {
        match send(address, "GET", "/", &[], None) {
            Ok(response) if response.status == 200 => return Ok(()),
            result if Instant::now() >= deadline => {
                bail!("server at {address} did not become ready: {result:?}")
            }
            _ => std::thread::sleep(Duration::from_millis(200)),
        }
    }
}

/// Checks the static web site: pages, scripts, lessons and the Pyodide runtime.
pub fn check_site(address: &str) -> Result<()> {
    let index = send(address, "GET", "/", &[], None)?;
    ensure!(index.status == 200, "GET / returned {}", index.status);
    ensure!(
        index.text().contains("app/main.js"),
        "index.html does not load app/main.js"
    );

    let section = send(address, "GET", "/vector/push/", &[], None)?;
    ensure!(
        section.status == 200 && section.text().contains("<base href=\"../../\" />"),
        "GET /vector/push/ returned {}: {}",
        section.status,
        section.text()
    );
    let redirect = send(address, "GET", "/vector/push", &[], None)?;
    ensure!(
        redirect.header("location") == Some("/vector/push/"),
        "GET /vector/push returned {} to {:?}",
        redirect.status,
        redirect.header("location")
    );

    let lessons = send(address, "GET", "/lessons.json", &[], None)?;
    ensure!(
        lessons.status == 200,
        "GET /lessons.json returned {}",
        lessons.status
    );
    let hello = &lessons.json()?["topics"][0]["sections"][0];
    ensure!(
        hello["id"] == "hello_world",
        "the first section is not hello_world: {hello}"
    );
    for language in ["python", "rust"] {
        let segments = hello["code"][language].as_array();
        let code: String = segments
            .into_iter()
            .flatten()
            .filter_map(|segment| segment["code"].as_str())
            .collect();
        ensure!(
            code.contains("Hello"),
            "hello_world has no {language} code: {code}"
        );
    }

    for (path, content_type) in [
        ("/style.css", "text/css"),
        ("/favicon.svg", "image/svg+xml"),
        ("/app/main.js", "javascript"),
        ("/app/python_worker.js", "javascript"),
        ("/service_worker.js", "javascript"),
        ("/pyodide/pyodide.mjs", "javascript"),
        ("/pyodide/pyodide.asm.mjs", "javascript"),
        ("/pyodide/pyodide.asm.wasm", "application/wasm"),
        ("/pyodide/python_stdlib.zip", "zip"),
        ("/pyodide/pyodide-lock.json", "json"),
    ] {
        let response = send(address, "HEAD", path, &[], None)?;
        ensure!(
            response.status == 200,
            "HEAD {path} returned {}",
            response.status
        );
        let actual = response.header("content-type").unwrap_or_default();
        ensure!(
            actual.contains(content_type),
            "{path} has content type {actual:?}, expected {content_type:?}"
        );
    }
    Ok(())
}

/// Checks that there is no API (the pure web version).
pub fn check_no_api(address: &str) -> Result<()> {
    let response = send(address, "GET", "/api/capabilities", &[], None)?;
    ensure!(
        response.status == 404,
        "GET /api/capabilities returned {}, expected 404",
        response.status
    );
    Ok(())
}

/// Checks the API of the local version: access control, capabilities and
/// running Rust programs.
pub fn check_local_api(address: &str, token: &str) -> Result<()> {
    let authorization = format!("Bearer {token}");
    let auth = [("Authorization", authorization.as_str())];

    let anonymous = send(address, "GET", "/api/capabilities", &[], None)?;
    ensure!(
        anonymous.status == 401,
        "API without token returned {}",
        anonymous.status
    );

    let rebinding = send(address, "GET", "/", &[("Host", "attacker.example")], None)?;
    ensure!(
        rebinding.status == 403,
        "foreign Host returned {}",
        rebinding.status
    );

    let body = json!({"language": "rust", "code": "fn main() {}"}).to_string();
    let cross_origin = send(
        address,
        "POST",
        "/api/run",
        &[auth[0], ("Origin", "http://attacker.example")],
        Some(&body),
    )?;
    ensure!(
        cross_origin.status == 403,
        "cross-origin run returned {}",
        cross_origin.status
    );

    let capabilities = send(address, "GET", "/api/capabilities", &auth, None)?;
    ensure!(
        capabilities.status == 200,
        "capabilities returned {}",
        capabilities.status
    );
    let capabilities = capabilities.json()?;
    ensure!(
        capabilities["mode"] == "local",
        "unexpected capabilities {capabilities}"
    );
    ensure!(
        capabilities["languages"]
            .as_array()
            .is_some_and(|languages| languages.iter().any(|language| language["id"] == "rust")),
        "Rust is not available: {capabilities}"
    );

    let hello = run(address, token, "rust", HELLO_RUST, "")?;
    ensure!(
        hello["phase"] == "run" && hello["exitCode"] == 0 && hello["stdout"] == "Hello, world!\n",
        "unexpected result for hello world: {hello}"
    );

    let echo = run(address, token, "rust", ECHO_RUST, "cs-study\n")?;
    ensure!(
        echo["stdout"] == "CS-STUDY\n",
        "unexpected result for stdin: {echo}"
    );

    let broken = run(address, token, "rust", "fn main() { undefined(); }", "")?;
    ensure!(
        broken["phase"] == "compile"
            && broken["compilerOutput"]
                .as_str()
                .is_some_and(|output| output.contains("error")),
        "unexpected result for a compile error: {broken}"
    );

    check_exercise(address, token)
}

/// Checks that an exercise compiles without warnings and reports failing tests
/// as long as it is not solved.
fn check_exercise(address: &str, token: &str) -> Result<()> {
    let lessons = send(address, "GET", "/lessons.json", &[], None)?.json()?;
    let segments = lessons["topics"]
        .as_array()
        .and_then(|topics| topics.iter().find(|topic| topic["id"] == "vector"))
        .and_then(|topic| topic["sections"][0]["code"]["rust"].as_array())
        .context("lessons.json has no Rust code for the first vector section")?;
    let program: String = segments
        .iter()
        .filter_map(|segment| segment["code"].as_str())
        .collect();
    let outcome = run(address, token, "rust", &program, "")?;
    ensure!(
        outcome["phase"] == "run"
            && outcome["exitCode"] == 1
            && outcome["compilerOutput"] == ""
            && outcome["stdout"]
                .as_str()
                .is_some_and(|output| output.contains("FAIL  ")),
        "unexpected result for an exercise: {outcome}"
    );
    Ok(())
}

const HELLO_RUST: &str = r#"fn main() {
    println!("Hello, world!");
}
"#;

const ECHO_RUST: &str = r#"fn main() {
    let mut line = String::new();
    std::io::stdin().read_line(&mut line).unwrap();
    print!("{}", line.to_uppercase());
}
"#;

/// Runs code through `POST /api/run` and returns the outcome.
pub fn run(address: &str, token: &str, language: &str, code: &str, stdin: &str) -> Result<Value> {
    let body = json!({"language": language, "code": code, "stdin": stdin}).to_string();
    let authorization = format!("Bearer {token}");
    let response = send(
        address,
        "POST",
        "/api/run",
        &[("Authorization", authorization.as_str())],
        Some(&body),
    )?;
    ensure!(
        response.status == 200,
        "POST /api/run returned {}: {}",
        response.status,
        response.text()
    );
    response.json()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_plain_responses() {
        let response =
            parse_response(b"HTTP/1.1 404 Not Found\r\nContent-Type: text/plain\r\n\r\nnope")
                .unwrap();
        assert_eq!(response.status, 404);
        assert_eq!(response.header("content-type"), Some("text/plain"));
        assert_eq!(response.text(), "nope");
    }

    #[test]
    fn parses_chunked_responses() {
        let raw = b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n4\r\nWiki\r\n5;x=y\r\npedia\r\n0\r\n\r\n";
        assert_eq!(parse_response(raw).unwrap().text(), "Wikipedia");
    }

    #[test]
    fn rejects_garbage() {
        assert!(parse_response(b"garbage").is_err());
    }
}
