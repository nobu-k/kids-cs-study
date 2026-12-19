def apply(table: Table, step: str, words: list[str], database: dict[str, Table]) -> Table:
    """Does one step of a query, and returns the new table."""
    match step:
        case "FROM":
            return database[words[0]]
        case "JOIN":
            return join(table, database[words[0]], words[2], words[4])
        case "WHERE":
            return choose_rows(table, words[0], words[1], read_value(words[2]))
        case "GROUP":
            return count_groups(table, words[0])
        case "ORDER":
            return sort_rows(table, words[0], words[-1] == "DESC")
        case "LIMIT":
            return Table(table.columns, table.rows[: int(words[0])])
        case "SELECT":
            return project(table, words)


def run(query: str, database: dict[str, Table]) -> Table:
    """Returns the result of a query. The database maps names to tables."""
    table = Table([], [])
    #: begin
    clauses = split_clauses(tokens(query))
    for step in plan(clauses):
        table = apply(table, step, clauses[step], database)
    #: end
    return table
