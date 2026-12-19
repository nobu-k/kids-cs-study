def to_columns(rows: list[list[int]]) -> list[list[int]]:
    """Returns the columns of a table as lists."""
    if not rows:
        return []
    columns = [[] for _ in rows[0]]
    #: begin
    for row in rows:
        for column, value in zip(columns, row):
            column.append(value)
    #: end
    return columns
