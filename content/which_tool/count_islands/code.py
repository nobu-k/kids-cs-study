def count_islands(rows: list[str]) -> int:
    """Returns the number of islands on the map. `#` is land, `.` is water."""
    # The column and the row of each cell with land.
    land = {(x, y) for y, row in enumerate(rows) for x, cell in enumerate(row) if cell == "#"}
    #: begin
    islands = 0
    while land:
        islands += 1
        waiting = [land.pop()]
        while waiting:
            x, y = waiting.pop()
            for neighbor in [(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)]:
                if neighbor in land:
                    land.remove(neighbor)
                    waiting.append(neighbor)
    return islands
    #: end
