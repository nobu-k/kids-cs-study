def check(numbers: list[int], target: int, expected: tuple[int, int] | None) -> None:
    actual = pair_in_sorted(numbers, target)
    actual = None if actual is None else tuple(actual)
    check_equal(f"pair_in_sorted({numbers}, {target})", actual, expected)


def test_at_both_ends():
    check([2, 3, 7, 11, 15, 19], 21, (0, 5))


def test_one_step_inside():
    check([2, 3, 7, 11, 15, 19], 22, (1, 5))


def test_in_the_middle():
    check([1, 5, 6, 20], 11, (1, 2))


def test_negative_numbers():
    check([-8, -3, 1, 4, 10], -2, (1, 2))


def test_equal_numbers():
    check([1, 4, 4, 9], 8, (1, 2))


def test_no_pair():
    check([1, 2, 4], 7, None)


def test_a_number_cannot_be_used_twice():
    check([1, 5, 12], 10, None)


def test_too_few_numbers():
    check([], 0, None)
    check([4], 4, None)


def test_many_numbers():
    numbers = list(range(0, 30000, 2))
    check_fast("Looking for a pair in 15000 numbers", lambda: pair_in_sorted(numbers, 30001))
