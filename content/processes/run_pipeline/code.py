def run_pipeline(line: str, lines: list[str]) -> list[str]:
    """Returns the output of commands that are connected with pipes."""
    #: begin
    for command in line.split("|"):
        lines = run_command(command.split(), lines)
    return lines
    #: end
