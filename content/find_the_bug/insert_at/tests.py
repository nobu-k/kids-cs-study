def check(numbers: list[int], position: int, value: int, expected: list[int]) -> None:
    what = f"{numbers} after insert_at(numbers, {position}, {value})"
    insert_at(numbers, position, value)
    check_equal(what, numbers, expected)


def test_at_the_end():
    check([5, 6, 7], 3, 9, [5, 6, 7, 9])


def test_before_the_last_one():
    check([5, 6, 7], 2, 9, [5, 6, 9, 7])


def test_in_the_middle():
    check([5, 6, 7], 1, 9, [5, 9, 6, 7])


def test_at_the_beginning():
    check([5, 6, 7, 8], 0, 9, [9, 5, 6, 7, 8])


def test_an_empty_list():
    check([], 0, 9, [9])
