def run_lengths(column: list[str]) -> list[tuple[str, int]]:
    """Returns pairs of a value and how many times it stands there in a row."""
    runs = []
    #: begin
    for value in column:
        if runs and runs[-1][0] == value:
            runs[-1] = (value, runs[-1][1] + 1)
        else:
            runs.append((value, 1))
    #: end
    return runs
