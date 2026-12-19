def check(numbers: list[int], expected: list[int]) -> None:
    check_equal(f"prefix_sums({numbers})", prefix_sums(numbers), expected)


def test_one_number():
    check([7], [0, 7])


def test_several_numbers():
    check([3, 1, 4, 1, 5], [0, 3, 4, 8, 9, 14])


def test_negative_numbers():
    check([5, -7, 2], [0, 5, -2, 0])


def test_no_numbers():
    check([], [0])


def test_the_numbers_stay_the_same():
    numbers = [3, 1, 4]
    prefix_sums(numbers)
    check_equal("the numbers after the call", numbers, [3, 1, 4])


def test_many_numbers():
    numbers = list(range(30000))
    check_fast("The sums of 30000 numbers", lambda: prefix_sums(numbers))
