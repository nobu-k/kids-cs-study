def check(numbers: list[int], expected: int) -> None:
    check_equal(f"largest({numbers})", largest(numbers), expected)


def test_in_the_middle():
    check([3, 9, 4], 9)


def test_at_the_beginning():
    check([8, 2, 5], 8)


def test_at_the_end():
    check([1, 2, 7], 7)


def test_one_number():
    check([6], 6)


def test_negative_numbers():
    check([-4, -2, -9], -2)
