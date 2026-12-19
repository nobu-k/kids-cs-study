def move_disk(towers: list[list[int]], source: int, target: int) -> bool:
    """Moves the top disk of `source` to `target` and returns True.

    If that is not allowed, it changes nothing and returns False.
    """
    #: begin
    if not can_move(towers, source, target):
        return False
    towers[target].append(towers[source].pop())
    return True
    #: end
