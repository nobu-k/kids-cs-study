def check(turns: list[int], expected: tuple[int, int]) -> None:
    check_equal(f"run_swaps({turns})", run_swaps(turns), expected)


def test_one_after_the_other():
    check([0, 0, 1, 1], (2, 0))


def test_somebody_was_faster():
    check([0, 1, 1, 0], (1, 1))


def test_and_try_again():
    check([0, 1, 1, 0, 0, 0], (2, 1))


def test_three_at_the_same_time():
    check([0, 1, 2, 0, 1, 2], (1, 2))


def test_nobody():
    check([], (0, 0))
