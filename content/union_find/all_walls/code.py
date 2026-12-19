def all_walls(width: int, height: int) -> list[tuple[int, int]]:
    """Returns a pair of cells for each wall between two neighbors."""
    #: begin
    walls = []
    for y in range(height):
        for x in range(width):
            cell = y * width + x
            if x + 1 < width:
                walls.append((cell, cell + 1))
            if y + 1 < height:
                walls.append((cell, cell + width))
    return walls
    #: end
