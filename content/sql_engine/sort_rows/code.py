def sort_rows(table: Table, name: str, descending: bool) -> Table:
    """Returns the table sorted by a column."""
    #: begin
    place = table.columns.index(name)
    rows = sorted(table.rows, key=lambda row: row[place], reverse=descending)
    return Table(table.columns, rows)
    #: end
