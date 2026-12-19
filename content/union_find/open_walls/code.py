def open_walls(cell_count, walls):
    """Returns the walls to open so that there is exactly one way between any two cells."""
    #: begin
    parents = list(range(cell_count))
    return [(a, b) for a, b in walls if union(parents, a, b)]
    #: end
