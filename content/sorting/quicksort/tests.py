def check(numbers: list[int]) -> None:
    result = list(numbers)
    quicksort(result)
    check_equal(f"quicksort({numbers})", result, sorted(numbers))


def test_the_example():
    check([5, 2, 9, 5, 1, 7, 5])


def test_short_lists():
    check([])
    check([8])
    check([2, 1])


def test_sorted_and_reversed_numbers():
    check([1, 2, 3, 4, 5, 6])
    check([6, 5, 4, 3, 2, 1])


def test_only_a_part():
    numbers = [9, 8, 7, 6, 5]
    sort_range(numbers, 1, 4)
    check_equal("sort_range([9, 8, 7, 6, 5], 1, 4)", numbers, [9, 6, 7, 8, 5])


def test_many_equal_numbers():
    numbers = [7] * 3000
    quicksort(numbers)
    check_equal("3000 equal numbers stay the same", numbers == [7] * 3000, True)


def test_many_numbers():
    numbers = many_numbers(500, 1000)
    expected = sorted(numbers)
    quicksort(numbers)
    check_equal("quicksort with 500 numbers is right", numbers == expected, True)
