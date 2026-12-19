def check(pairs: list[tuple[int, int]], expected: bool) -> None:
    check_equal(f"is_serializable({pairs})", is_serializable(pairs), expected)


def test_no_arrows():
    check([], True)


def test_a_chain():
    check([(1, 2), (2, 3)], True)


def test_a_circle_of_two():
    check([(1, 2), (2, 1)], False)


def test_a_circle_behind_a_chain():
    check([(1, 2), (2, 3), (3, 4), (4, 2)], False)


def test_two_ways_to_the_same_end():
    check([(1, 2), (1, 3), (2, 4), (3, 4)], True)
