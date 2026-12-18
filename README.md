# cs-study

Lessons on implementing data structures and algorithms. Each lesson is a short
explanation plus a program that students edit and run in the page.

The course comes in two versions with the same web UI:

| | Pure web version | Local version |
|---|---|---|
| What it is | Static files (any static host) | A Docker container the student runs on their own computer |
| Python | In the browser ([Pyodide](https://pyodide.org): CPython compiled to WebAssembly) | In the browser (same as the web version) |
| Rust | Code can be read and edited, not run | Compiled with `rustc` and run by the local server |
| Server needed | No | Only `localhost` |

## Quick start

Everything is built and tested with [Bazel](https://bazel.build) (via
[Bazelisk](https://github.com/bazelbuild/bazelisk); the version is pinned in
`.bazelversion`). Bazel downloads every toolchain it needs (Rust, Node.js,
TypeScript, esbuild, pnpm), so nothing else has to be installed, except Docker
for the container image.

```sh
bazel test //...          # build everything and run all tests
bazel run //:web          # preview the pure web version at http://localhost:8000
bazel run //:local        # run the local version without Docker (uses Bazel's rustc)
bazel run //:image        # load the container image into Docker as cs-study:latest
```

Starting the local version from the image:

```sh
docker run --rm -p 127.0.0.1:8080:8080 cs-study:latest
```

The server prints a URL like `http://localhost:8080/#token=...`. Open it: the
token in it gives the page access to the code-running API (see
[Security](#security)). Without the token, the page still works but only runs
Python.

Pass server options as environment variables or as arguments after the image name
(`docker run ... cs-study:latest --help` lists them), e.g.
`-e CS_STUDY_TOKEN=...` for a fixed token.

## Deploying

- **Pure web version:** `bazel build //web:site_tar` builds a `.tar.gz` of the
  static site (`//web:site` is the same as a directory). Upload its contents to any
  static host. It needs no special headers; `.wasm` files should be served as
  `application/wasm`.
- **Local version:** `bazel build //docker:image_tarball` builds a tarball for
  `docker load -i`. Alternatively, push `//docker:image` to a registry with an
  `oci_push` target (from rules_oci).

## Repository layout

| Path | Contents |
|---|---|
| `web/` | The web UI (TypeScript, bundled with esbuild) and the static site `//web:site` |
| `content/` | Lessons: `content/lessons/<id>/`, bundled into `lessons.json` |
| `server/` | The local server (Rust, axum): serves the site and compiles/runs Rust code |
| `docker/` | The container image (rules_oci) and its end-to-end test |
| `tools/content_bundler/` | Turns lesson Markdown/TOML into `lessons.json` |
| `tools/output_test/` | Test driver comparing a program's output with an expected file |
| `tools/e2e/` | End-to-end checks shared by the server and image tests |

### How it fits together

- The UI asks `GET api/capabilities` which languages the server can run. On a static
  host there is no API, so the page is the pure web version. When served by the
  local server, it adds runners for the server's languages.
- Python runs in a Web Worker with Pyodide in both versions. Pyodide is served from
  the site itself (`pyodide/`), not from a CDN, so the local version works offline.
- Rust is sent to `POST api/run`. The server compiles it with `rustc` (no Cargo,
  no crates beyond `std`) and runs it with time, output, memory and file-size limits.
- The image is based on the official `rust` image of the same release as the
  Bazel Rust toolchain, so lessons are tested with the same compiler students use.

## Adding a lesson

1. Create `content/lessons/<id>/` (the id is `snake_case`) with:
   - `lesson.toml`: `title` and `summary`
   - `README.md`: the explanation (Markdown)
   - `main.py` and/or `main.rs`: the starting code
   - `expected_output.txt`: what the code prints
   - optionally a stdin file, given as `stdin = "input.txt"`
   - `BUILD.bazel`:

     ```starlark
     load("//content:lesson.bzl", "lesson")

     lesson(name = "<id>")  # languages = ["python", "rust"] by default
     ```
2. Add `//content/lessons/<id>` to `lessons` in `content/BUILD.bazel` (the order
   there is the order in the UI).
3. `bazel test //content/...` runs the Rust code natively and the Python code
   under Pyodide in Node.js, and checks both print `expected_output.txt`.

## Development

- **Formatting:** `bazel run @rules_rust//:rustfmt` formats the Rust code;
  `rustfmt_test` targets check it in `bazel test //...`.
- **Lints:** `bazel build --config=lint //...` runs Clippy.
- **Type checking:** `//web:ts` type-checks the TypeScript (part of `bazel test //...`).
- **Container test:** `bazel test //docker:image_e2e_test` loads the image, starts
  a container and runs the end-to-end checks against it. It needs Docker, so it is
  tagged `manual` and is not part of `//...`.

### Dependencies

- **Rust crates:** edit the `Cargo.toml` files, then refresh `Cargo.lock`:

  ```sh
  bazel run @rules_rust//tools/upstream_wrapper:cargo -- generate-lockfile --manifest-path "$PWD/Cargo.toml"
  ```

  New crates are then available as `@crates//:<name>`. A new Cargo package must be
  added to `crate.from_cargo` in `MODULE.bazel`.
- **npm packages:** edit `package.json`, then refresh `pnpm-lock.yaml`:

  ```sh
  bazel run -- @pnpm --dir "$PWD" install --lockfile-only
  ```

  Packages are available as `//:node_modules/<name>`. Packages that need install
  scripts must be listed under `allowBuilds` in `pnpm-workspace.yaml`.
- **Rust version:** the version in `MODULE.bazel` (`rust.toolchain`) and the base
  image (`oci.pull`, pinned by digest) should be the same release.
- **TypeScript** is pinned to 6.x: the TypeScript 7 native compiler is not yet
  supported by rules_ts.

## Security

The local server runs students' code without a sandbox beyond the container, so
it only accepts requests from the student's own browser:

- The container port is published on `127.0.0.1` only, and the server only accepts
  `Host: localhost` / `127.0.0.1` / `[::1]` (against DNS rebinding).
- `/api` rejects cross-origin requests (`Origin`, `Sec-Fetch-Site`) and requires
  the access token printed at startup (`Authorization: Bearer`). The page stores the
  token from the URL fragment in `localStorage`.
- In the container, programs run as `nobody`. Each run gets a fresh directory and
  limits on CPU time, wall time, memory, file size and output. At most
  `--max-concurrent-runs` programs run at a time.
