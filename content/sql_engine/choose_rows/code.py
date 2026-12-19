def choose_rows(table: Table, name: str, operator: str, value: Value) -> Table:
    """Returns the rows for which the condition holds, as a table."""
    #: begin
    place = table.columns.index(name)
    compare = {
        "=": lambda other: other == value,
        "<": lambda other: other < value,
        ">": lambda other: other > value,
    }[operator]
    rows = [row for row in table.rows if compare(row[place])]
    return Table(table.columns, rows)
    #: end
