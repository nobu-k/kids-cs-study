# cs-study

A course on computer science in which students write everything themselves: data structures and
algorithms, and then small versions of a computer, an operating system, a programming language, a
database, a neuron and more. They edit and run code right in the page. Each topic is split into sections that teach
one thing each, e.g. one method. In a section, students write one small piece of a
program; the code it builds on and the tests are provided, but folded.

**Try it:** <https://nobu-k.github.io/kids-cs-study/> (the web version, with Python and SQL)

- **Start here:** how the page works, and what O(n) means.
- **Elementary algorithms:** recursion, searching and sorting.
- **Data structures** from the vector to the trie, and **algorithms** from graphs to dynamic
  programming.
- **Puzzles**, e.g. a maze, and **projects**, e.g. a spell checker. They lead from the model
  and the data structure to the algorithm. At the end, there is a complete program.
- **How computers work:** from a single logic gate to a computer that runs programs.
- **Operating systems:** processes and a shell, scheduling, virtual memory, a file system, disks,
  threads and locks, permissions, containers, and at the end a small kernel. Computers, threads and
  networks are simulated, so that each run is the same.
- **Languages:** an interpreter, a compiler, a garbage collector, and what no program can do.
- **Databases:** real SQL, from the first `SELECT` to indexes, with wrong queries to repair and a
  mystery to solve. Then the inside: pages on the disk, B-trees, a key-value store, a query
  planner, transactions, full-text search, and a small SQL database that students write themselves.
- **Networks:** packets and routers, encryption, and many computers that have to agree.
- **Pictures and learning:** computer graphics up to a shaded ball, machine learning, and a tiny
  language model. The students' code draws the pictures.
- **Practice:** wrong programs in which students find the bug, and problems for which they
  choose the data structure themselves.

What helps students:

- The tests show what was expected and what came out, side by side, and lead to the line.
- **Step through** runs the student's own Python code line by line, with its variables and a
  picture of its lists, chains and trees.
- Hints can be revealed one after the other, and then an answer.
- Animations show how the elements move, in nearly every section. Some sections measure the student's code, draw a
  chart, and estimate how long it would take with much more data.
- Some programs are correct, but would run for thousands of years. Students watch them, see the
  estimate, and then find the idea that saves them.
- Some days after a section was solved, the start page asks questions about it. The pauses
  between them get longer.
- Code and progress are stored in the browser. They can be saved to a file and loaded in another
  browser.
- After the first visit, the web version works without an internet connection.

The course comes in two versions with the same web UI:

| | Pure web version | Local version |
|---|---|---|
| What it is | Static files (any static host) | A Docker container the student runs on their own computer |
| Python | In the browser ([Pyodide](https://pyodide.org): CPython compiled to WebAssembly) | In the browser (same as the web version) |
| SQL | In the browser (SQLite, which is part of Pyodide) | In the browser (same as the web version) |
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
  `application/wasm`. The workflow [pages.yml](.github/workflows/pages.yml) runs the tests of the page,
  and publishes each push to `main` on GitHub Pages.
- **Local version:** `bazel build //docker:image_tarball` builds a tarball for
  `docker load -i`. Alternatively, push `//docker:image` to a registry with an
  `oci_push` target (from rules_oci).

## Repository layout

| Path | Contents |
|---|---|
| `web/` | The web UI (TypeScript, bundled with esbuild) and the static site `//web:site` |
| `web/src/animation/` | The animations: one module per topic, and the player |
| `web/src/steps/` | "Step through": records a run of the student's Python code and draws each step |
| `content/` | The course content: one package per topic, bundled into `lessons.json` |
| `server/` | The local server (Rust, axum): serves the site and compiles/runs Rust code |
| `docker/` | The container image (rules_oci) and its end-to-end test |
| `tools/content_bundler/` | Builds `lessons.json` and the page of each section, and assembles each section's program |
| `tools/section_test/` | Test driver for the Rust programs of the sections |
| `tools/e2e/` | End-to-end checks shared by the server and image tests |

### How it fits together

- The UI asks `GET api/capabilities` which languages the server can run. On a static
  host there is no API, so the page is the pure web version. When served by the
  local server, it adds runners for the server's languages.
- Python runs in a Web Worker with Pyodide in both versions. Pyodide is served from
  the site itself (`pyodide/`), not from a CDN, so the local version works offline.
- SQL is run by the same worker. [sql_program.ts](web/src/sql_program.ts) wraps the program into a
  Python program that uses SQLite in memory, runs the query and the tests, and prints the tables that
  the page shows.
- "Step through" runs a single test with a trace function ([tracer.ts](web/src/steps/tracer.ts))
  that records the variables and the objects they lead to. Then
  [drawing.ts](web/src/steps/drawing.ts) turns each step into a frame, like those of the
  animations.
- Each section has its own address, e.g. `vector/push/`. The site contains a page for each of them
  ([pages.rs](tools/content_bundler/src/pages.rs)), so the addresses work on any static host without
  special rules. Inside the page, [router.ts](web/src/router.ts) only changes the address, and nothing
  is loaded again. Every page has a `<base>` element, so all relative addresses begin at the top of the
  site, which can be in any directory.
- In the web version, a service worker ([service_worker.ts](web/src/service_worker.ts)) keeps a copy
  of the site. It is only used if the server cannot be reached, so updates arrive at once.
- Rust is sent to `POST api/run`. The server compiles it with `rustc` (no Cargo,
  no crates beyond `std`) and runs it with time, output, memory and file-size limits.
- The image is based on the official `rust` image of the same release as the
  Bazel Rust toolchain, so the content is tested with the same compiler students use.

## Writing content

A topic is a package `content/<topic>/` with a `BUILD.bazel` that lists its sections in
order. Ids and directory names are `snake_case`.

```starlark
load("//content:topic.bzl", "topic")

topic(
    name = "vector",
    sections = ["push", "pop", "grow"],
)
```

| File | Contents |
|---|---|
| `topic.toml` | `title`, `summary` and `part` of the topic, and optionally `after` and `independent` |
| `base.py`, `base.rs` | Code that all sections build on, e.g. the type and its constructor |
| `helpers.py`, `helpers.rs` | Optional functions for the tests of all sections, e.g. `check_fast` from `content/shared/` |
| `<section>/section.toml` | `title`, `summary`, `hints`, and optionally `animation`, `needs`, `show_baseline`, `questions` and `formerly` |
| `<section>/README.md` | The explanation shown above the code |
| `<section>/code.py`, `code.rs` | The section's code, including the solution |
| `<section>/tests.py`, `tests.rs` | Tests of that code |
| `<section>/measure.py`, `measure.rs` | Optional code that measures how long that code takes |

The program of a section is assembled from these files: the base, the solutions of all
earlier sections, the section's own code, and its tests. Only the section's own code can be
edited, and it lacks the solution, which is marked with `begin` and `end`:

```python
def push(self, value: int) -> None:
    """Adds `value` after the last element."""
    #: begin
    if self._length == len(self._buffer):
        self._grow()
    self._buffer[self._length] = value
    self._length += 1
    #: end
```

In an exercise about finding a bug, the wrong code stands between `bug` and `begin`. Students
start with it instead of an empty function. It can also be correct, but hopelessly slow (see
[Programs that never finish](#programs-that-never-finish)).

All functions have type annotations, except the tests themselves. They are the same as in Rust where
possible, but a data structure that students build contains `int` in Python, so that they do not have
to know generic types. `python_types_test` checks them with Pyright, together with the solutions, the
tests and the measurements. Names for long types, like `type Maze = list[list[str]]`, belong into the
base.

A section should fit into a short break. So the build fails if students would have to write more
than 12 lines (without comments and closing brackets; lines that they start with do not count).
There are two ways to make a section smaller:

- **Split it** if it contains two ideas: a helper function becomes a section of its own before it.
- **Provide the rest** if only a part of it is new: put the known lines before `begin` or after
  `end`. If the new lines are in the middle, put the known code between `bug` and `begin`, with a
  comment at the place where something is missing.

The description should be short, too: the build fails if more than 180 words are visible, without
code and tables. It ends with `### Your task`. The headings that follow, such as `### Cost` or
`### In standard libraries`, are folded on the page under "Good to know". A link to another section
looks like this: `[linear search](searching/linear_search/)`.

Such `#:` (Rust: `//:`) comments also divide the base into parts that are folded or
visible; [annotated.rs](tools/content_bundler/src/annotated.rs) describes them all. Parts that
several topics share are in `content/shared/`.

- **Adding a section:** create its directory and add it to `sections`.
- **Reordering sections:** change the order of `sections`. If a section's code or tests use
  another section, list that one in `needs` in `section.toml`. Then its code is provided even
  if it comes later.
- **Renaming a section, or replacing it by another one:** add the old name to `formerly` in
  `section.toml`. Then old links lead to the new section.
- **Adding a topic:** create its package and add it to `topics` in `content/BUILD.bazel`. The
  code of earlier sections is inserted at the line `#: sections` (Rust: `//: sections`) of the
  base. If the sections do not build on each other, set `independent = true` in `topic.toml`.
  Then a program contains only the sections listed in `needs`.
- **Order of the topics:** `after` in `topic.toml` lists the topics that this one builds on. The page
  suggests to do them first, and the build fails if one of them comes later.
- **Testing:** `bazel test //content/...` checks for every section and language that the
  solution passes the tests, and that the code students start with runs but fails them, or never
  finishes. If there are measurements, it checks that they work. For every topic, it checks the types
  in Python.

A test may read the standard input, e.g. so that students can try their own text. Then the page
shows a field for it.

A section without `begin` and `end` has no tests. Its code is shown completely, and an
optional `expected_output.txt` says what it must print. Later sections do not contain it.

### SQL topics

A topic can be in SQL instead of Python and Rust. Then it has `base.sql`, and its sections have
`code.sql` and `tests.sql`, with `--:` in front of `begin`, `end` and the others. `base.sql` contains the
tables, e.g. those of the library in `content/shared/library.sql`, and then the line `-- @query`. Such topics set `independent = true`,
and have no measurements and no "Step through". A section that was solved in SQL counts for every language.

Each test begins with a new database: the tables, then optional statements that change the data, and
then the student's SQL. It compares the rows of the last query with those in the comment:

```sql
-- @test a new book
INSERT INTO book VALUES (13, 'Dracula', NULL, 'novel', 1897, 418);
-- @expect
-- title   | pages
-- Dracula | 418
```

| Line | Meaning |
|---|---|
| `-- @expect` | The rows that the student's query returns. `in order` after it: their order matters. `named`: the names of the columns matter, too |
| `-- @check SELECT …` | Runs this query after the student's SQL. The rows that follow are its result |
| `-- @then INSERT …` | Runs this after the student's SQL, e.g. to try a new table or a trigger |
| `-- @refuse INSERT …` | The database must refuse this, e.g. because of a foreign key |
| `-- @plan SELECT …` | The rows that follow are the query plan, e.g. to see that an index is used |
| `-- @steps 8000` | The student's SQL may not need more steps than this |

### Hints

Every exercise needs `hints`, a list of Markdown texts in `section.toml`. Students reveal them
one after the other, and can see the answer after the last one. So begin with the idea and
end with the details.

### Questions

Questions help students to remember a section some days later. The right choice comes first; the
page mixes them. All texts are Markdown.

```toml
[[questions]]
question = "What does it cost to remove the **first** of n elements?"
choices = ["O(n)", "O(1)", "O(log n)"]
explanation = "All the others move one slot to the left."
```

Ask about the idea, not about the syntax, so that the question fits all languages. The right choice
should not be recognizable by its length.

### Animations

`animation = "<id>"` in `section.toml` shows an animation from
[catalog.ts](web/src/animation/catalog.ts) above the code. An animation is a function that
returns frames. Each frame is a caption with shapes and links at fixed places. The player moves
every shape to its place in the next frame, so a shape needs the same id in all of them.
[scene.ts](web/src/animation/scene.ts) has the types, and
[layout.ts](web/src/animation/layout.ts) places arrays, trees, graphs and tables.

Most short animations are just written down, frame by frame. [story.ts](web/src/animation/story.ts)
draws lines of boxes, trees, graphs and maps from texts like these, in which each letter after the
bar marks a box, e.g. `f` for "look here" and `d` for "done":

```ts
story(
  "Add up the numbers",
  ["Take the first number: 0 + 3 = 3.", "numbers: 3 5 2 | f..", "result: 3 | d"],
  ["Take the next number: 3 + 5 = 8.", "numbers: 3 5 2 | mf.", "result: 8 | d"],
);
```

[table_stories.ts](web/src/animation/table_stories.ts) does the same for tables and queries.

`//web:animation_test` checks the frames of all animations.

### Measurements

`measure.py` and `measure.rs` define `measure_all`. It calls `measure` with a title, the sizes,
and up to three functions that get a size and return a time.
`content/harness/measure.*` provides `measure`, `time_of` and `random_numbers`. List the
sections whose functions are measured in `needs`.

Below the chart, the page estimates the times for much larger sizes
([forecast.ts](web/src/forecast.ts)). If there are none, e.g. because a board has a fixed size, print
`@bounded` first.

### Pictures that programs draw

A test can call `show_picture(caption, rows)` from `content/harness/`. Each character of a row is a
colored cell: the digits `0` to `9` are gray, from black to white, and `r`, `g`, `b`, `y`, `o`, `p`,
`c`, `m` and `#` are colors. Several pictures in a test become an animation that the page plays.
So students see what their own code does. Call it before the checks, so that they also see wrong
pictures.

A line `@table`, a tab, a caption, a tab, and `{"columns": [...], "rows": [[...]]}` becomes a table.
`content/sql_engine/helpers.*` has a function for it.

### Programs that never finish

To let students experience why the cost matters, give them a correct but slow program, and end
`tests.py` and `tests.rs` with `check_finishes` from `content/harness/`:

```python
def test_the_last_field_of_the_board():
    check_finishes("fields", [16, 18, 20, 22, 64], grains, 9223372036854775808)
```

It calls the function for each size and checks the last result. The page shows the times in a table,
counts the seconds for the last size, and estimates how long it would take. With the slow program,
the first sizes should take between about 1 and 500 ms, so that the estimate is good and nobody
waits for it. So they usually differ between Python and Rust. Rust programs are stopped after 10
seconds, and their output appears at the end.

## Development

- **Formatting:** `bazel run @rules_rust//:rustfmt` formats the Rust code;
  `rustfmt_test` targets check it in `bazel test //...`.
- **Lints:** `bazel build --config=lint //...` runs Clippy.
- **Type checking:** `//web:ts` type-checks the TypeScript (part of `bazel test //...`).
- **Tests of the page:** [app_test.mjs](web/testing/app_test.mjs) opens the complete page in
  [jsdom](https://github.com/jsdom/jsdom), with the real content and Python.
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
- **Pyodide:** after an update, also update the texts in [licenses.txt](web/licenses.txt), which is
  part of the site.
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
