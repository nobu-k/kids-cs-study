def check(numbers: list[int], limit: int) -> None:
    check_equal(f"counting_sort({numbers}, {limit})", counting_sort(numbers, limit), sorted(numbers))


def test_the_example():
    check([2, 0, 3, 2, 0, 2], 4)


def test_the_smallest_and_the_largest_number():
    check([9, 0, 9, 0], 10)


def test_numbers_that_do_not_occur():
    check([7, 3], 20)


def test_an_empty_list():
    check([], 5)


def test_many_numbers():
    numbers = many_numbers(1000, 10)
    is_right = counting_sort(numbers, 10) == sorted(numbers)
    check_equal("counting_sort with 1000 numbers is right", is_right, True)
