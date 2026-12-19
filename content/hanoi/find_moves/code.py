def find_moves(count: int, source: int, target: int, spare: int) -> list[tuple[int, int]]:
    """Returns the moves (from, to) that bring `count` disks from `source` to `target`."""
    #: begin
    if count == 0:
        return []
    moves = find_moves(count - 1, source, spare, target)
    moves.append((source, target))
    moves += find_moves(count - 1, spare, target, source)
    return moves
    #: end
