def solve_hanoi(count: int) -> list[list[list[int]]]:
    """Returns the towers before the first move, and after each move."""
    #: begin
    towers = new_towers(count)
    situations = [[list(tower) for tower in towers]]
    for source, target in find_moves(count, 0, 2, 1):
        move_disk(towers, source, target)
        situations.append([list(tower) for tower in towers])
    return situations
    #: end
