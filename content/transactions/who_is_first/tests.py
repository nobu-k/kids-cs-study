def check(steps: list[Step], expected: list[tuple[int, int]]) -> None:
    check_equal(f"who_is_first({steps})", who_is_first(steps), expected)


def test_in_both_directions():
    check(
        [(1, "read", "x"), (2, "write", "x"), (2, "read", "y"), (1, "write", "y")],
        [(1, 2), (2, 1)],
    )


def test_one_after_the_other():
    check([(1, "read", "x"), (1, "write", "x"), (2, "read", "x"), (2, "write", "x")], [(1, 2)])


def test_only_reading():
    check([(1, "read", "x"), (2, "read", "x"), (3, "read", "x")], [])


def test_three_transactions():
    check(
        [(3, "write", "x"), (1, "read", "x"), (2, "write", "y"), (1, "write", "y")],
        [(2, 1), (3, 1)],
    )
