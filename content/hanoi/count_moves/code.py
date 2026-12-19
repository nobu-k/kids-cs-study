def count_moves(count: int) -> int:
    """Returns the number of moves that a tower of `count` disks needs."""
    #: begin
    if count == 0:
        return 0
    return 2 * count_moves(count - 1) + 1
    #: end
