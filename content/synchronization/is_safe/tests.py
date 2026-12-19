def check(free: int, programs: list[tuple[int, int]], expected: bool) -> None:
    check_equal(f"is_safe({free}, {programs})", is_safe(free, programs), expected)


def test_the_example():
    check(3, [(5, 4), (2, 2), (2, 6)], True)


def test_too_little_is_left():
    check(1, [(5, 4), (2, 2), (2, 6)], False)


def test_one_can_finish_but_not_the_others():
    check(2, [(1, 2), (4, 9), (3, 8)], False)


def test_nothing_more_is_needed():
    check(0, [(7, 0), (1, 5)], True)


def test_no_programs():
    check(0, [], True)
