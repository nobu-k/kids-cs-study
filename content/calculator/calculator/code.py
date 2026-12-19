def run_program(lines: list[str]) -> list[str]:
    """Runs all lines, and returns the result of each line as a text."""
    variables = {}
    results = []
    #: begin
    for line in lines:
        try:
            results.append(f"{run_line(line, variables):g}")
        except (ValueError, ZeroDivisionError) as error:
            results.append(f"mistake: {error}")
    #: end
    return results
