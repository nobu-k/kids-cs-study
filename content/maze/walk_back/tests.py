# A search from (0, 0) in a room with two rows and three columns.
PREVIOUS = {
    (0, 0): None,
    (0, 1): (0, 0),
    (1, 0): (0, 0),
    (0, 2): (0, 1),
    (1, 1): (0, 1),
    (1, 2): (0, 2),
}


def check(goal: Position, expected: list[Position] | None) -> None:
    check_equal(f"walk_back(previous, {goal})", walk_back(PREVIOUS, goal), expected)


def test_one_step():
    check((1, 0), [(0, 0), (1, 0)])


def test_several_steps():
    check((1, 1), [(0, 0), (0, 1), (1, 1)])
    check((1, 2), [(0, 0), (0, 1), (0, 2), (1, 2)])


def test_the_start_is_the_goal():
    check((0, 0), [(0, 0)])


def test_the_goal_has_not_been_found():
    check((5, 5), None)
