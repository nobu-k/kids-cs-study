def distance(a: str, b: str) -> int:
    """Returns the smallest number of changes that turn `a` into `b`."""
    #: begin
    row = list(range(len(b) + 1))
    for letter in a:
        row = next_row(row, letter, b)
    return row[-1]
    #: end
