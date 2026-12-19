def check_merge(values: list[int], others: list[int], expected: list[int]) -> None:
    l = list_of(values)
    l.merge(list_of(others))
    check_equal(f"the elements of {values} merged with {others}", elements(l), expected)


def test_merge_two_lists():
    check_merge([2, 7, 9], [1, 5], [1, 2, 5, 7, 9])


def test_merge_when_one_list_is_smaller():
    check_merge([1, 2], [5, 7, 9], [1, 2, 5, 7, 9])
    check_merge([5, 7, 9], [1, 2], [1, 2, 5, 7, 9])


def test_merge_equal_elements():
    check_merge([1, 2, 2], [2, 3], [1, 2, 2, 2, 3])


def test_merge_empty_lists():
    check_merge([1, 2], [], [1, 2])
    check_merge([], [1, 2], [1, 2])
    check_merge([], [], [])


def test_equal_elements_of_this_list_go_first():
    # In Python, False is equal to 0, and True is equal to 1.
    l = list_of([0, 1])
    l.merge(list_of([False, True]))
    check_equal("the elements", repr(elements(l)), "[0, False, 1, True]")
