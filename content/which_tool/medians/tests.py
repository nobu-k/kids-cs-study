def check(numbers: list[int], expected: list[int]) -> None:
    check_equal(f"medians({numbers})", medians(numbers), expected)


def test_the_example():
    check([5, 1, 9, 2, 7], [5, 1, 5, 2, 5])


def test_one_number():
    check([3], [3])


def test_no_numbers():
    check([], [])


def test_ascending_numbers():
    check([1, 2, 3, 4, 5, 6], [1, 1, 2, 2, 3, 3])


def test_descending_numbers():
    check([6, 5, 4, 3, 2, 1], [6, 5, 5, 4, 4, 3])


def test_equal_and_negative_numbers():
    check([-2, 4, 4, -2, -2], [-2, -2, 4, -2, -2])


def test_thousands_of_numbers():
    numbers = scrambled(14000)
    check_fast("medians with 14000 numbers", lambda: medians(numbers))
    check_equal("the last median of 0 to 13999", medians(numbers)[-1], 6999)
