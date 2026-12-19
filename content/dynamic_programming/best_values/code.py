def best_values(items, capacity):
    """Returns the table of the best values: a row for each number of items, a column for each capacity."""
    #: begin
    table = [[0] * (capacity + 1)]
    for weight, value in items:
        previous = table[-1]
        row = []
        for c in range(capacity + 1):
            best = previous[c]
            if weight <= c:
                best = max(best, value + previous[c - weight])
            row.append(best)
        table.append(row)
    return table
    #: end
