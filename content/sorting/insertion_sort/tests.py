def check(numbers: list[int]) -> None:
    result = list(numbers)
    insertion_sort(result)
    check_equal(f"insertion_sort({numbers})", result, sorted(numbers))


def test_a_few_numbers():
    check([2, 7, 9, 5])
    check([3, 1, 2])


def test_the_smallest_number_is_last():
    check([4, 5, 6, 1])


def test_sorted_and_reversed_numbers():
    check([1, 2, 3, 4, 5])
    check([5, 4, 3, 2, 1])


def test_equal_numbers():
    check([2, 1, 2, 1, 2])


def test_short_lists():
    check([])
    check([8])


def test_many_numbers():
    numbers = many_numbers(200, 1000)
    expected = sorted(numbers)
    insertion_sort(numbers)
    check_equal("insertion_sort with 200 numbers is right", numbers == expected, True)
