def check(numbers: list[int], expected: int) -> None:
    check_equal(f"largest({numbers})", largest(numbers), expected)


def test_positive_numbers():
    check([3, 8, 5], 8)


def test_the_last_one_is_the_largest():
    check([1, 2, 3], 3)


def test_some_negative_numbers():
    check([-4, 7, -2], 7)


def test_only_negative_numbers():
    check([-4, -1, -9], -1)


def test_a_single_number():
    check([-5], -5)
