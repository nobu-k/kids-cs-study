def open_walls(cell_count: int, walls: list[tuple[int, int]]) -> list[tuple[int, int]]:
    """Returns the walls to open so that there is exactly one way between any two cells."""
    #: begin
    parents = list(range(cell_count))
    return [(a, b) for a, b in walls if union(parents, a, b)]
    #: end
