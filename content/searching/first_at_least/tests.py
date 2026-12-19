def check(numbers: list[int], wanted: int, expected: int) -> None:
    check_equal(f"first_at_least({numbers}, {wanted})", first_at_least(numbers, wanted), expected)


def test_a_number_that_is_there():
    check([2, 4, 6, 9, 12], 6, 2)
    check([2, 4, 6, 9, 12], 2, 0)
    check([2, 4, 6, 9, 12], 12, 4)


def test_the_first_of_equal_numbers():
    check([2, 4, 4, 4, 9, 12], 4, 1)
    check([5, 5, 5, 5], 5, 0)


def test_a_missing_number():
    check([2, 4, 4, 4, 9, 12], 5, 4)
    check([2, 4, 4, 4, 9, 12], 3, 1)


def test_smaller_and_larger_than_all():
    check([2, 4, 6], 1, 0)
    check([2, 4, 6], 20, 3)


def test_short_lists():
    check([], 1, 0)
    check([8], 8, 0)
    check([8], 9, 1)


def test_a_million_numbers():
    numbers = [i // 1000 for i in range(1000000)]
    check_equal("the first position of 500, if each number is there 1000 times", first_at_least(numbers, 500), 500000)
    check_fast("500 searches in a million numbers", lambda: [first_at_least(numbers, 2 * i) for i in range(500)])
