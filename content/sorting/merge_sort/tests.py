def check(numbers: list[int]) -> None:
    check_equal(f"merge_sort({numbers})", merge_sort(numbers), sorted(numbers))


def test_four_numbers():
    check([7, 2, 9, 5])


def test_an_odd_number_of_numbers():
    check([3, 1, 2])
    check([5, 1, 4, 2, 3])


def test_short_lists():
    check([])
    check([8])
    check([2, 1])


def test_equal_numbers():
    check([2, 1, 2, 1, 2, 2])


def test_the_list_does_not_change():
    numbers = [3, 1, 2]
    merge_sort(numbers)
    check_equal("the list after merge_sort", numbers, [3, 1, 2])


def test_many_numbers():
    check_equal(
        "merge_sort with 5000 numbers",
        merge_sort(many_numbers(5000, 10000)) == sorted(many_numbers(5000, 10000)),
        True,
    )
