def check(numbers: list[int], value: int, expected: list[int]) -> None:
    what = f"{numbers} after remove_all(numbers, {value})"
    remove_all(numbers, value)
    check_equal(what, numbers, expected)


def test_one_element():
    check([1, 2, 3], 2, [1, 3])


def test_elements_at_both_ends():
    check([2, 1, 3, 2], 2, [1, 3])


def test_elements_next_to_each_other():
    check([1, 2, 2, 3], 2, [1, 3])


def test_all_elements():
    check([2, 2, 2], 2, [])


def test_nothing_to_remove():
    check([1, 3], 2, [1, 3])
