def project(table, names):
    """Returns a table with these columns only."""
    #: begin
    places = [table.columns.index(name) for name in names]
    rows = [[row[place] for place in places] for row in table.rows]
    return Table(names, rows)
    #: end
