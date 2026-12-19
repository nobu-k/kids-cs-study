def steps_back(previous: dict[Position, Position | None], cell: Position) -> int:
    """Counts the steps from `cell` back to the start."""
    steps = 0
    while previous[cell] is not None:
        row, column = cell
        cell = previous[cell]
        distance = abs(cell[0] - row) + abs(cell[1] - column)
        check_equal(f"the number of steps from {cell} to {(row, column)}", distance, 1)
        steps += 1
        if steps > len(previous):
            raise CheckFailed("the way back never arrives at the start")
    return steps


def test_the_start_has_no_previous_cell():
    check_equal("explore(maze, (0, 0))", explore(maze_of("S#"), (0, 0)), {(0, 0): None})


def test_a_corridor():
    expected = {(0, 0): None, (0, 1): (0, 0), (0, 2): (0, 1)}
    check_equal("explore(maze, (0, 0))", explore(maze_of("S G"), (0, 0)), expected)


def test_the_sample():
    previous = explore(maze_of(SAMPLE), (1, 1))
    check_equal("the number of cells found", len(previous), 13)
    check_equal("the cell before the goal", previous[4, 5], (3, 5))
    check_equal("the number of steps to the goal", steps_back(previous, (4, 5)), 7)


def test_the_ways_are_as_short_as_possible():
    # In an open room, the shortest way to a cell can be calculated.
    previous = explore(maze_of("\n".join(["      "] * 5)), (1, 2))
    for row in range(5):
        for column in range(6):
            steps = steps_back(previous, (row, column))
            expected = abs(row - 1) + abs(column - 2)
            check_equal(f"the number of steps to {(row, column)}", steps, expected)


def test_a_part_that_cannot_be_reached():
    found = explore(maze_of("S #G"), (0, 0))
    check_equal("the cells found (sorted by the test)", sorted(found), [(0, 0), (0, 1)])
