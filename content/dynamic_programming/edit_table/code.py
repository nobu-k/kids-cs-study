def edit_table(a: str, b: str) -> list[list[int]]:
    """Returns the distances between the beginnings of `a` (rows) and `b` (columns)."""
    #: begin
    table = [list(range(len(b) + 1))]
    for i in range(1, len(a) + 1):
        above = table[i - 1]
        row = [i]
        for j in range(1, len(b) + 1):
            row.append(fewest_changes(a[i - 1], b[j - 1], above[j - 1], above[j], row[j - 1]))
        table.append(row)
    return table
    #: end
