def check(first: list[int], second: list[int], expected: list[int]) -> None:
    check_equal(f"intersect({first}, {second})", intersect(first, second), expected)


def test_white_whale():
    check([0, 3, 5, 8, 9], [0, 2, 5, 7, 9], [0, 5, 9])


def test_nothing_in_common():
    check([1, 3, 5], [2, 4, 6], [])


def test_one_list_is_contained_in_the_other_one():
    check([2, 4], [1, 2, 3, 4, 5], [2, 4])


def test_an_empty_list():
    check([], [1, 2], [])
    check([1, 2], [], [])
