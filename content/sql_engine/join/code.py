def join(left: Table, right: Table, left_name: str, right_name: str) -> Table:
    """Returns the pairs of rows with equal values in these columns."""
    i = left.columns.index(left_name)
    j = right.columns.index(right_name)
    rows = []
    #: begin
    for first in left.rows:
        for second in right.rows:
            if first[i] == second[j]:
                rows.append(first + second)
    #: end
    return Table(left.columns + right.columns, rows)
