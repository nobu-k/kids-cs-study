"""section_test: checks the compiled programs of a course section."""

def _section_test_impl(ctx):
    executable = ctx.actions.declare_file(ctx.label.name)
    ctx.actions.symlink(
        output = executable,
        target_file = ctx.executable._driver,
        is_executable = True,
    )
    env = {"SECTION_SOLUTION": ctx.executable.solution.short_path}
    files = [ctx.executable.solution]
    targets = [ctx.attr.solution, ctx.attr._driver]
    if ctx.executable.starter:
        env["SECTION_STARTER"] = ctx.executable.starter.short_path
        files.append(ctx.executable.starter)
        targets.append(ctx.attr.starter)
    if ctx.executable.measure:
        env["SECTION_MEASURE"] = ctx.executable.measure.short_path
        files.append(ctx.executable.measure)
        targets.append(ctx.attr.measure)
    if ctx.file.expected_output:
        env["SECTION_EXPECTED_OUTPUT"] = ctx.file.expected_output.short_path
        files.append(ctx.file.expected_output)
    return [
        DefaultInfo(
            executable = executable,
            runfiles = ctx.runfiles(files = files).merge_all([
                target[DefaultInfo].default_runfiles
                for target in targets
            ]),
        ),
        RunEnvironmentInfo(environment = env),
    ]

section_test = rule(
    implementation = _section_test_impl,
    doc = """Checks that a section's solution works and that its starter code does not yet.

`solution` must exit with code 0 and, if given, print exactly `expected_output`.
`starter` must run and report failing tests. `measure` must print measurements. The
driver is //tools/section_test.
""",
    test = True,
    attrs = {
        "expected_output": attr.label(
            doc = "File with the solution's exact standard output.",
            allow_single_file = True,
        ),
        "measure": attr.label(
            doc = "The program that measures the solution.",
            executable = True,
            cfg = "target",
        ),
        "solution": attr.label(
            doc = "The section's program with the solution.",
            executable = True,
            cfg = "target",
            mandatory = True,
        ),
        "starter": attr.label(
            doc = "For exercises: the program students start with.",
            executable = True,
            cfg = "target",
        ),
        "_driver": attr.label(
            default = "//tools/section_test",
            executable = True,
            cfg = "target",
        ),
    },
)
