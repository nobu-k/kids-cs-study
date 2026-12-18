//! cs-study local server.
//!
//! Serves the web UI and, unless `--static-only` is given, an API that compiles
//! and runs code for languages that need a local toolchain (currently Rust).

use std::fs::File;
use std::io::Read;
use std::net::SocketAddr;
use std::path::{Path, PathBuf};
use std::time::Duration;

use anyhow::{Context, Result, bail};
use clap::Parser;
use cs_study_server::app::{self, AppConfig};
use cs_study_server::rust_runner::{RustConfig, RustRunner};
use cs_study_server::security::AccessPolicy;

/// Serves the cs-study web UI and runs code that needs a local toolchain.
#[derive(Debug, Parser)]
#[command(name = "cs_study_server", args_override_self = true)]
struct Args {
    /// Address to listen on. In a container, listen on 0.0.0.0 and publish the
    /// port on 127.0.0.1 only (docker run -p 127.0.0.1:8080:8080 ...).
    #[arg(long, env = "CS_STUDY_LISTEN", default_value = "127.0.0.1:8080")]
    listen: SocketAddr,

    /// Directory containing the built web site (index.html, app/, pyodide/, lessons.json).
    #[arg(long, env = "CS_STUDY_SITE")]
    site: PathBuf,

    /// Serve only the static site, like the pure web version (no /api).
    #[arg(long)]
    static_only: bool,

    /// Access token required by the API. A random token is generated when omitted.
    #[arg(long, env = "CS_STUDY_TOKEN", hide_env_values = true)]
    token: Option<String>,

    /// Additional host name accepted in the Host header (localhost, 127.0.0.1
    /// and [::1] are always accepted). Can be repeated.
    #[arg(long = "allow-host", value_name = "HOST")]
    allow_hosts: Vec<String>,

    /// Base URL printed at startup. Defaults to http://localhost:<port>.
    #[arg(long, env = "CS_STUDY_PUBLIC_URL")]
    public_url: Option<String>,

    /// The rustc used to compile Rust programs.
    #[arg(long, env = "CS_STUDY_RUSTC", default_value = "rustc")]
    rustc: PathBuf,

    /// Rust edition used to compile programs.
    #[arg(long, default_value = "2024")]
    rust_edition: String,

    /// Time limit for running a program, in seconds.
    #[arg(long, default_value_t = 10)]
    run_timeout_secs: u64,

    /// Time limit for compiling a program, in seconds.
    #[arg(long, default_value_t = 60)]
    compile_timeout_secs: u64,

    /// Memory (address space) limit for a running program, in MiB.
    #[arg(long, default_value_t = 1024)]
    memory_limit_mib: u64,

    /// Maximum number of programs compiled or run at the same time.
    #[arg(long, default_value_t = 2)]
    max_concurrent_runs: usize,
}

#[tokio::main]
async fn main() -> Result<()> {
    let args = Args::parse();
    let site = args
        .site
        .canonicalize()
        .with_context(|| format!("site directory {} not found", args.site.display()))?;
    if !site.join("index.html").is_file() {
        bail!(
            "{} does not contain index.html (build it with: bazel build //web:site)",
            site.display()
        );
    }

    let token = match args.token.as_deref().map(str::trim) {
        Some(token) if !token.is_empty() => token.to_owned(),
        _ => generate_token()?,
    };
    let rust = if args.static_only {
        None
    } else {
        start_rust(&args).await
    };

    let listener = tokio::net::TcpListener::bind(args.listen)
        .await
        .with_context(|| format!("failed to listen on {}", args.listen))?;
    let address = listener.local_addr()?;
    // Machine-readable first line, used by the end-to-end tests.
    println!("listening on {address}");
    print_banner(&args, address, &token, rust.as_ref(), &site);

    let router = app::router(AppConfig {
        site_dir: site,
        static_only: args.static_only,
        policy: AccessPolicy::new(token, args.allow_hosts.clone()),
        rust,
        max_concurrent_runs: args.max_concurrent_runs,
    });
    axum::serve(listener, router)
        .with_graceful_shutdown(shutdown_signal())
        .await
        .context("server error")?;
    eprintln!("cs-study server stopped");
    Ok(())
}

async fn start_rust(args: &Args) -> Option<RustRunner> {
    let mut config = RustConfig::new(absolute_program_path(&args.rustc));
    config.edition = args.rust_edition.clone();
    config.compile_limits.timeout = Duration::from_secs(args.compile_timeout_secs);
    config.run_limits.timeout = Duration::from_secs(args.run_timeout_secs);
    config.run_limits.max_memory_bytes = Some(args.memory_limit_mib * 1024 * 1024);
    match RustRunner::new(config).await {
        Ok(runner) => Some(runner),
        Err(error) => {
            eprintln!("warning: Rust support is disabled: {error:#}");
            None
        }
    }
}

/// Programs are started from temporary working directories, so a relative path
/// such as `toolchain/bin/rustc` must be made absolute. Bare names are looked up
/// in PATH and stay as they are. Symlinks are kept (rustup proxies rely on them).
fn absolute_program_path(program: &Path) -> PathBuf {
    if program.components().count() > 1 {
        std::path::absolute(program).unwrap_or_else(|_| program.to_path_buf())
    } else {
        program.to_path_buf()
    }
}

fn generate_token() -> Result<String> {
    let mut bytes = [0u8; 16];
    File::open("/dev/urandom")
        .and_then(|mut random| random.read_exact(&mut bytes))
        .context("failed to read /dev/urandom to generate an access token")?;
    Ok(bytes.iter().map(|byte| format!("{byte:02x}")).collect())
}

fn print_banner(
    args: &Args,
    address: SocketAddr,
    token: &str,
    rust: Option<&RustRunner>,
    site: &Path,
) {
    let base = args
        .public_url
        .clone()
        .unwrap_or_else(|| format!("http://localhost:{}", address.port()));
    let base = base.trim_end_matches('/');
    println!();
    println!(
        "cs-study ({})",
        if args.static_only {
            "web version preview"
        } else {
            "local version"
        }
    );
    println!("  site:   {}", site.display());
    println!("  Python: runs in the browser (Pyodide)");
    if !args.static_only {
        match rust {
            Some(rust) => println!("  Rust:   {}", rust.version()),
            None => println!("  Rust:   unavailable (rustc not found)"),
        }
        println!();
        println!("Open this URL in your browser (it contains your access token):");
        println!();
        println!("    {base}/#token={token}");
    } else {
        println!();
        println!("Open this URL in your browser:");
        println!();
        println!("    {base}/");
    }
    println!();
}

async fn shutdown_signal() {
    let interrupt = async {
        let _ = tokio::signal::ctrl_c().await;
    };
    #[cfg(unix)]
    let terminate = async {
        use tokio::signal::unix::{SignalKind, signal};
        match signal(SignalKind::terminate()) {
            Ok(mut terminate) => {
                terminate.recv().await;
            }
            Err(_) => std::future::pending::<()>().await,
        }
    };
    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();
    tokio::select! {
        () = interrupt => {}
        () = terminate => {}
    }
}
