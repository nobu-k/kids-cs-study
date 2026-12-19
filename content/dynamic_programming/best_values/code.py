def best_values(items: list[tuple[int, int]], capacity: int) -> list[list[int]]:
    """Returns the table of the best values: a row for each number of items, a column for each capacity."""
    #: begin
    table = [[0] * (capacity + 1)]
    for weight, value in items:
        row = []
        for c in range(capacity + 1):
            row.append(best_with_item(table[-1], c, weight, value))
        table.append(row)
    return table
    #: end
