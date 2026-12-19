def edit_table(a, b):
    """Returns the distances between the beginnings of `a` (rows) and `b` (columns)."""
    #: begin
    table = [list(range(len(b) + 1))]
    for i in range(1, len(a) + 1):
        row = [i]
        for j in range(1, len(b) + 1):
            if a[i - 1] == b[j - 1]:
                row.append(table[i - 1][j - 1])
            else:
                row.append(1 + min(table[i - 1][j - 1], table[i - 1][j], row[j - 1]))
        table.append(row)
    return table
    #: end
