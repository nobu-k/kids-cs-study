def edit_steps(a, b, table):
    """Returns the changes that turn `a` into `b`, using the table from edit_table."""
    #: begin
    steps = []
    i, j = len(a), len(b)
    while i > 0 or j > 0:
        if i > 0 and j > 0 and a[i - 1] == b[j - 1]:
            steps.append(f"keep {a[i - 1]}")
            i, j = i - 1, j - 1
        elif i > 0 and j > 0 and table[i - 1][j - 1] == table[i][j] - 1:
            steps.append(f"replace {a[i - 1]} by {b[j - 1]}")
            i, j = i - 1, j - 1
        elif i > 0 and table[i - 1][j] == table[i][j] - 1:
            steps.append(f"delete {a[i - 1]}")
            i -= 1
        else:
            steps.append(f"insert {b[j - 1]}")
            j -= 1
    steps.reverse()
    return steps
    #: end
