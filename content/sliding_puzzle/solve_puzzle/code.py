def solve_puzzle(board: Board) -> list[Board] | None:
    """Returns the boards of a shortest solution, from `board` to GOAL, or None."""
    #: begin
    if not can_be_solved(board):
        return None
    previous = explore(board)
    solution = []
    step = GOAL
    while step is not None:
        solution.append(step)
        step = previous[step]
    solution.reverse()
    return solution
    #: end
