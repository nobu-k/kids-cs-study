def check_digit(numbers: list[int], power: int, expected: list[int]) -> None:
    check_equal(f"sort_by_digit({numbers}, {power})", sort_by_digit(numbers, power), expected)


def test_the_ones():
    check_digit([45, 170, 24, 2], 1, [170, 2, 24, 45])


def test_the_tens():
    check_digit([170, 2, 24, 45], 10, [2, 24, 45, 170])


def test_a_digit_that_is_missing_counts_as_zero():
    check_digit([150, 7, 30], 100, [7, 30, 150])


def test_the_same_digit():
    check_digit([29, 21, 25, 10], 10, [10, 29, 21, 25])


def test_radix_sort():
    numbers = [170, 45, 75, 90, 802, 24, 2, 66]
    check_equal(f"radix_sort({numbers})", radix_sort(numbers), sorted(numbers))


def test_radix_sort_with_many_numbers():
    numbers = many_numbers(500, 30000)
    check_equal("radix_sort with 500 numbers is right", radix_sort(numbers) == sorted(numbers), True)
