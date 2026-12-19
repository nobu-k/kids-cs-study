def next_row(rule, row):
    """Returns the row below this one."""
    #: begin
    n = len(row)
    return [next_cell(rule, row[i - 1], row[i], row[(i + 1) % n]) for i in range(n)]
    #: end
