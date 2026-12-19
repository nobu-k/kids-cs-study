"""Rules and macros for the course content.

The course consists of topics, e.g. a data structure, and each topic of sections.
A section teaches one thing, e.g. one method of the data structure. A topic is a
package under //content with the files described in
//tools/content_bundler:src/topic.rs.

`topic()` declares a topic and, for each section and language, a test of the
programs that the UI runs:

  * the solution must pass the section's tests (or print expected_output.txt, for
    a section without tests);
  * the code students start with must run, but fail the tests;
  * the section's measurements, if it has any, must work with the solution;
  * the type annotations of the topic's Python programs must be complete and fit
    together.

Rust is compiled with the Bazel Rust toolchain (the same release as the rustc in
the local version's container image). Python runs under Pyodide in Node.js, i.e.
with the same runtime and the same code (//web:src/python_exec.ts) as in the
browser.
"""

load("@aspect_rules_js//js:defs.bzl", "js_test")
load("@rules_rust//rust:defs.bzl", "rust_binary")
load("//tools/section_test:defs.bzl", "section_test")

TopicInfo = provider(
    doc = "The sources of a topic.",
    fields = {
        "dir": "str: path of the topic's source directory.",
        "files": "depset[File]: all source files.",
        "id": "str: topic id, used in lessons.json and in URLs.",
        "sections": "list[str]: section ids, in order.",
    },
)

def _topic_sources_impl(ctx):
    files = depset(ctx.files.srcs)
    return [
        DefaultInfo(files = files),
        TopicInfo(
            dir = ctx.label.package,
            files = files,
            id = ctx.label.name,
            sections = ctx.attr.sections,
        ),
    ]

_topic_sources = rule(
    implementation = _topic_sources_impl,
    doc = "Collects the files of a topic. Use the `topic` macro instead.",
    attrs = {
        "sections": attr.string_list(mandatory = True),
        "srcs": attr.label_list(allow_files = True, mandatory = True),
    },
    provides = [TopicInfo],
)

_BUNDLER_ATTRS = {
    "_bundler": attr.label(
        default = "//tools/content_bundler",
        executable = True,
        cfg = "exec",
    ),
    "_python_harness": attr.label(
        default = "//content/harness:harness.py",
        allow_single_file = True,
    ),
    "_python_measure": attr.label(
        default = "//content/harness:measure.py",
        allow_single_file = True,
    ),
    "_rust_harness": attr.label(
        default = "//content/harness:harness.rs",
        allow_single_file = True,
    ),
    "_rust_measure": attr.label(
        default = "//content/harness:measure.rs",
        allow_single_file = True,
    ),
}

def _run_bundler(ctx, topics, out, command, mnemonic):
    """Runs //tools/content_bundler on the given TopicInfos."""
    spec = ctx.actions.declare_file(ctx.label.name + ".spec.json")
    harnesses = [
        ctx.file._python_harness,
        ctx.file._python_measure,
        ctx.file._rust_harness,
        ctx.file._rust_measure,
    ]
    ctx.actions.write(spec, json.encode_indent({
        "harness": {
            "python": ctx.file._python_harness.path,
            "rust": ctx.file._rust_harness.path,
        },
        "measure_harness": {
            "python": ctx.file._python_measure.path,
            "rust": ctx.file._rust_measure.path,
        },
        "topics": [
            {"dir": topic.dir, "id": topic.id, "sections": topic.sections}
            for topic in topics
        ],
    }))
    ctx.actions.run(
        executable = ctx.executable._bundler,
        arguments = ["--spec", spec.path, "--out", out.path] + command,
        inputs = depset(
            [spec] + harnesses,
            transitive = [topic.files for topic in topics],
        ),
        outputs = [out],
        mnemonic = mnemonic,
        progress_message = "Generating %{output}",
    )

def _course_impl(ctx):
    _run_bundler(
        ctx,
        topics = [target[TopicInfo] for target in ctx.attr.topics],
        out = ctx.outputs.out,
        command = ["bundle"],
        mnemonic = "BundleCourse",
    )
    return [DefaultInfo(files = depset([ctx.outputs.out]))]

course = rule(
    implementation = _course_impl,
    doc = "Builds lessons.json, which the web UI loads, from topics in the given order.",
    attrs = _BUNDLER_ATTRS | {
        "out": attr.output(mandatory = True),
        "topics": attr.label_list(
            doc = "`topic` targets, in the order shown in the UI.",
            providers = [TopicInfo],
            mandatory = True,
        ),
    },
)

def _section_program_impl(ctx):
    _run_bundler(
        ctx,
        topics = [ctx.attr.topic[TopicInfo]],
        out = ctx.outputs.out,
        command = [
            "program",
            "--section",
            ctx.attr.section,
            "--language",
            ctx.attr.language,
            "--variant",
            ctx.attr.variant,
        ],
        mnemonic = "SectionProgram",
    )
    return [DefaultInfo(files = depset([ctx.outputs.out]))]

_section_program = rule(
    implementation = _section_program_impl,
    doc = "Generates the program of one section, as the UI runs it.",
    attrs = _BUNDLER_ATTRS | {
        "language": attr.string(values = ["python", "rust", "sql"], mandatory = True),
        "out": attr.output(mandatory = True),
        "section": attr.string(mandatory = True),
        "topic": attr.label(providers = [TopicInfo], mandatory = True),
        "variant": attr.string(values = ["starter", "solution", "measure"], mandatory = True),
    },
)

def _exists(path):
    return bool(native.glob([path], allow_empty = True))

def topic(name, sections, visibility = ["//content:__pkg__"]):
    """Declares a topic and tests for its sections.

    Generates `name`, for the `topics` of `course`, and for each section
    `<section>_python_test`, `<section>_rust_test` and `<section>_sql_test`, depending on the
    languages that it has code for. A topic with Python also gets a `python_types_test`.

    Args:
        name: the topic id, used in lessons.json and in URLs.
        sections: the directories of the topic's sections, in the order in which
            students work on them. Sections can be reordered freely: the code a
            section builds on is provided even if its own section comes later.
        visibility: visibility of the topic target.
    """
    _topic_sources(
        name = name,
        srcs = native.glob(["**"], exclude = ["BUILD.bazel"]) + ["//content/shared"],
        sections = sections,
        visibility = visibility,
    )
    typed_programs = []
    for section in sections:
        expected_output = section + "/expected_output.txt"
        if not _exists(expected_output):
            expected_output = None
        if _exists(section + "/code.py"):
            typed_programs += _python_test(name, section, expected_output).values()
        if _exists(section + "/code.rs"):
            _rust_test(name, section, expected_output)
        if _exists(section + "/code.sql"):
            _python_test(name, section, expected_output, language = "sql", extension = "sql")
    if typed_programs:
        js_test(
            name = "python_types_test",
            size = "small",
            data = typed_programs + ["//:node_modules/pyright"],
            entry_point = "//web:check_python_types",
            env = {"PROGRAMS": " ".join(["$(rootpath %s)" % program for program in typed_programs])},
        )

def _programs(topic, section, language, extension):
    """Generates the program variants to test; returns {variant: file name}."""
    files = {}
    variants = ["solution"]
    if _exists("{}/tests.{}".format(section, extension)):
        variants.append("starter")
    if _exists("{}/measure.{}".format(section, extension)):
        variants.append("measure")
    for variant in variants:
        files[variant] = "{}_{}.{}".format(section, variant, extension)
        _section_program(
            name = "{}_{}_{}_source".format(section, language, variant),
            testonly = True,
            out = files[variant],
            language = language,
            section = section,
            topic = ":" + topic,
            variant = variant,
        )
    return files

def _python_test(topic, section, expected_output, language = "python", extension = "py"):
    """Tests programs that run in the browser; returns {variant: file name}.

    Python contains the database engine for SQL.
    """
    programs = _programs(topic, section, language, extension)
    env = {"SECTION_LANGUAGE": language}
    env.update({
        "SECTION_" + variant.upper(): "$(rootpath %s)" % program
        for variant, program in programs.items()
    })
    data = programs.values() + ["//web:python_section_runtime"]
    if expected_output:
        env["SECTION_EXPECTED_OUTPUT"] = "$(rootpath %s)" % expected_output
        data.append(expected_output)
    js_test(
        name = "{}_{}_test".format(section, language),
        size = "small",
        data = data,
        entry_point = "//web:run_python_section",
        env = env,
    )
    return programs

def _rust_test(topic, section, expected_output):
    programs = _programs(topic, section, "rust", "rs")
    binaries = {}
    for variant, program in programs.items():
        binaries[variant] = "{}_rust_{}".format(section, variant)
        rust_binary(
            name = binaries[variant],
            testonly = True,
            srcs = [program],
            # Students should not see warnings about code that is not theirs.
            rustc_flags = ["-Dwarnings"],
            # Teaching code is not idiomatic in every way that Clippy expects.
            tags = ["no-clippy"],
        )
    section_test(
        name = section + "_rust_test",
        size = "small",
        expected_output = expected_output,
        **binaries
    )
