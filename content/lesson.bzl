"""Rules and macros for lessons.

A lesson lives in its own package under //content/lessons and contains:

    lesson.toml          title and summary
    README.md            the description shown above the editor (Markdown)
    main.py, main.rs     the code for each language (starter code / reference solution)
    expected_output.txt  exactly what each program must print
    stdin.txt            (optional) standard input fed to the programs

`lesson()` declares the lesson for the content bundle and one test per language
that runs the code and compares its output with expected_output.txt:

  * Rust is compiled with the Bazel Rust toolchain (the same release as the
    rustc in the local version's container image);
  * Python runs under Pyodide in Node.js, i.e. the same runtime and the same
    harness (//web:src/python_exec.ts) as the browser.
"""

load("@aspect_rules_js//js:defs.bzl", "js_test")
load("@rules_rust//rust:defs.bzl", "rust_binary")
load("//tools/output_test:defs.bzl", "program_output_test")

LessonInfo = provider(
    doc = "The source files of one lesson.",
    fields = {
        "code": "dict[str, File]: code keyed by language id.",
        "id": "str: lesson id (used in lessons.json and in URLs).",
        "meta": "File: lesson.toml.",
        "readme": "File: README.md.",
        "stdin": "File or None: standard input for the programs.",
    },
)

def _lesson_data_impl(ctx):
    code = {}
    for target, language in ctx.attr.code.items():
        files = target.files.to_list()
        if len(files) != 1:
            fail("the {} code must be a single file".format(language))
        if language in code:
            fail("more than one file for language " + language)
        code[language] = files[0]
    files = [ctx.file.meta, ctx.file.readme] + code.values()
    if ctx.file.stdin:
        files.append(ctx.file.stdin)
    return [
        LessonInfo(
            id = ctx.label.name,
            meta = ctx.file.meta,
            readme = ctx.file.readme,
            code = code,
            stdin = ctx.file.stdin,
        ),
        DefaultInfo(files = depset(files)),
    ]

lesson_data = rule(
    implementation = _lesson_data_impl,
    doc = "Collects the files of one lesson. Use the `lesson` macro instead.",
    attrs = {
        "code": attr.label_keyed_string_dict(
            doc = "Code files mapped to their language id.",
            allow_files = True,
            mandatory = True,
        ),
        "meta": attr.label(allow_single_file = [".toml"], mandatory = True),
        "readme": attr.label(allow_single_file = [".md"], mandatory = True),
        "stdin": attr.label(allow_single_file = True),
    },
    provides = [LessonInfo],
)

def _lessons_bundle_impl(ctx):
    lessons = []
    inputs = []
    for target in ctx.attr.lessons:
        info = target[LessonInfo]
        lessons.append({
            "code": {language: file.path for language, file in info.code.items()},
            "id": info.id,
            "meta": info.meta.path,
            "readme": info.readme.path,
            "stdin": info.stdin.path if info.stdin else None,
        })
        inputs.extend([info.meta, info.readme] + info.code.values())
        if info.stdin:
            inputs.append(info.stdin)
    spec = ctx.actions.declare_file(ctx.label.name + ".spec.json")
    ctx.actions.write(spec, json.encode_indent({"lessons": lessons}))
    ctx.actions.run(
        executable = ctx.executable._bundler,
        arguments = ["--spec", spec.path, "--out", ctx.outputs.out.path],
        inputs = inputs + [spec],
        outputs = [ctx.outputs.out],
        mnemonic = "BundleLessons",
        progress_message = "Bundling lessons into %{output}",
    )
    return [DefaultInfo(files = depset([ctx.outputs.out]))]

lessons_bundle = rule(
    implementation = _lessons_bundle_impl,
    doc = "Builds lessons.json (loaded by the web UI) from lessons, in the given order.",
    attrs = {
        "lessons": attr.label_list(
            doc = "`lesson` targets, in the order shown in the UI.",
            providers = [LessonInfo],
            mandatory = True,
        ),
        "out": attr.output(mandatory = True),
        "_bundler": attr.label(
            default = "//tools/content_bundler",
            executable = True,
            cfg = "exec",
        ),
    },
)

_CODE_FILES = {
    "python": "main.py",
    "rust": "main.rs",
}

def lesson(
        name,
        languages = ["python", "rust"],
        stdin = None,
        expected_output = "expected_output.txt",
        visibility = ["//content:__pkg__"],
        **kwargs):
    """Declares a lesson and tests for its code.

    Generates:
      <name>              the lesson data, for //content:lessons
      <name>_rust_test    runs main.rs and compares its output (if "rust" is in languages)
      <name>_python_test  runs main.py under Pyodide and compares its output (if "python" is in languages)

    Args:
        name: the lesson id, used in lessons.json and in URLs.
        languages: the languages this lesson has code for.
        stdin: optional file fed to the programs' standard input.
        expected_output: file with the exact expected standard output.
        visibility: visibility of the lesson data target.
        **kwargs: attributes for the generated tests (e.g. tags, size).
    """
    for language in languages:
        if language not in _CODE_FILES:
            fail("unsupported language {} (supported: {})".format(language, ", ".join(_CODE_FILES.keys())))

    lesson_data(
        name = name,
        meta = "lesson.toml",
        readme = "README.md",
        code = {_CODE_FILES[language]: language for language in languages},
        stdin = stdin,
        visibility = visibility,
    )

    if "rust" in languages:
        rust_binary(
            name = name + "_rust",
            srcs = [_CODE_FILES["rust"]],
            testonly = True,
        )
        program_output_test(
            name = name + "_rust_test",
            program = ":" + name + "_rust",
            expected = expected_output,
            stdin = stdin,
            **kwargs
        )

    if "python" in languages:
        env = {
            "LESSON_CODE": "$(rootpath %s)" % _CODE_FILES["python"],
            "LESSON_EXPECTED_OUTPUT": "$(rootpath %s)" % expected_output,
        }
        data = [
            _CODE_FILES["python"],
            expected_output,
            "//web:python_lesson_runtime",
        ]
        if stdin:
            env["LESSON_STDIN"] = "$(rootpath %s)" % stdin
            data.append(stdin)
        js_test(
            name = name + "_python_test",
            entry_point = "//web:run_python_lesson",
            data = data,
            env = env,
            **kwargs
        )
