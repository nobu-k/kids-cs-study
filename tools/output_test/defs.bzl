"""program_output_test: checks the standard output of a program."""

def _program_output_test_impl(ctx):
    executable = ctx.actions.declare_file(ctx.label.name)
    ctx.actions.symlink(
        output = executable,
        target_file = ctx.executable._driver,
        is_executable = True,
    )
    program = ctx.executable.program
    files = [program, ctx.file.expected]
    env = {
        "OUTPUT_TEST_EXPECTED": ctx.file.expected.short_path,
        "OUTPUT_TEST_PROGRAM": program.short_path,
    }
    if ctx.file.stdin:
        files.append(ctx.file.stdin)
        env["OUTPUT_TEST_STDIN"] = ctx.file.stdin.short_path
    runfiles = ctx.runfiles(files = files).merge_all([
        ctx.attr.program[DefaultInfo].default_runfiles,
        ctx.attr._driver[DefaultInfo].default_runfiles,
    ])
    return [
        DefaultInfo(executable = executable, runfiles = runfiles),
        RunEnvironmentInfo(environment = env),
    ]

program_output_test = rule(
    implementation = _program_output_test_impl,
    doc = """Runs `program` and checks that it succeeds and prints exactly `expected`.

The test driver is //tools/output_test (Rust).
""",
    test = True,
    attrs = {
        "expected": attr.label(
            doc = "File with the expected standard output.",
            allow_single_file = True,
            mandatory = True,
        ),
        "program": attr.label(
            doc = "The program to run.",
            executable = True,
            cfg = "target",
            mandatory = True,
        ),
        "stdin": attr.label(
            doc = "Optional file fed to the program's standard input.",
            allow_single_file = True,
        ),
        "_driver": attr.label(
            default = "//tools/output_test",
            executable = True,
            cfg = "target",
        ),
    },
)
