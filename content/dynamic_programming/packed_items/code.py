def packed_items(
    items: list[tuple[int, int]], capacity: int, table: list[list[int]]
) -> list[int]:
    """Returns the numbers of the items in the best selection, using the table from best_values."""
    #: begin
    packed = []
    for row in range(len(items), 0, -1):
        if table[row][capacity] != table[row - 1][capacity]:
            packed.append(row - 1)
            capacity -= items[row - 1][0]
    packed.reverse()
    return packed
    #: end
