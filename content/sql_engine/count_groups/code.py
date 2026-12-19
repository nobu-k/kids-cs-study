def count_groups(table: Table, name: str) -> Table:
    """Returns a table with each value of a column, and how many rows have it."""
    place = table.columns.index(name)
    counts = {}
    #: begin
    for row in table.rows:
        counts[row[place]] = counts.get(row[place], 0) + 1
    #: end
    rows = [[value, count] for value, count in sorted(counts.items())]
    return Table([name, "count"], rows)
