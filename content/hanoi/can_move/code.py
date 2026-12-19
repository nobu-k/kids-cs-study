def can_move(towers: list[list[int]], source: int, target: int) -> bool:
    """Returns True if the top disk of `source` may be put on `target`."""
    #: begin
    if not towers[source]:
        return False
    if not towers[target]:
        return True
    return towers[source][-1] < towers[target][-1]
    #: end
