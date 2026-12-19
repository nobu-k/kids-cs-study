def check(left: list[int], right: list[int]) -> None:
    expected = sorted(left + right)
    check_equal(f"merge({left}, {right})", merge(left, right), expected)


def test_the_example():
    check([2, 7, 9], [1, 5, 8])


def test_one_list_is_much_longer():
    check([4], [1, 2, 3, 5, 6, 7])
    check([1, 2, 3, 5, 6, 7], [4])


def test_all_numbers_of_one_list_are_smaller():
    check([1, 2], [8, 9])
    check([8, 9], [1, 2])


def test_equal_numbers():
    check([1, 3, 3], [1, 3])


def test_empty_lists():
    check([], [1, 2])
    check([1, 2], [])
    check([], [])


def test_the_lists_do_not_change():
    left, right = [1, 4], [2, 3]
    merge(left, right)
    check_equal("the lists after merge", (left, right), ([1, 4], [2, 3]))
