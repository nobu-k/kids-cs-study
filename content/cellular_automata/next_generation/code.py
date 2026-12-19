def next_generation(grid: list[list[int]]) -> list[list[int]]:
    """Returns the grid after one step."""
    #: begin
    result = []
    for i, row in enumerate(grid):
        counts = [count_neighbors(grid, i, j) for j in range(len(row))]
        result.append([int(n == 3 or (n == 2 and cell == 1)) for n, cell in zip(counts, row)])
    return result
    #: end
