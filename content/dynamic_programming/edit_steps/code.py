def describe(step, a, b, i, j):
    """Returns a step as a text, e.g. "keep l" or "replace h by m"."""
    if step == "replace":
        return f"replace {a[i - 1]} by {b[j - 1]}"
    if step == "insert":
        return f"insert {b[j - 1]}"
    return f"{step} {a[i - 1]}"


def edit_steps(a, b, table):
    """Returns the changes that turn `a` into `b`, using the table from edit_table."""
    #: begin
    steps = []
    i, j = len(a), len(b)
    while i > 0 or j > 0:
        step = last_step(a, b, table, i, j)
        steps.append(describe(step, a, b, i, j))
        if step != "insert":
            i -= 1
        if step != "delete":
            j -= 1
    steps.reverse()
    return steps
    #: end
