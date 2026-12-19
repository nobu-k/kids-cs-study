def check_split(values: list[int], first: list[int], second: list[int]) -> None:
    l = list_of(values)
    second_half = l.split()
    if second_half is None:
        raise CheckFailed("l.split(): expected a list, got None")
    check_equal(f"the first half of {values}", elements(l), first)
    check_equal(f"the second half of {values}", elements(second_half), second)


def test_split_an_even_number_of_elements():
    check_split([7, 2, 9, 5], [7, 2], [9, 5])


def test_split_an_odd_number_of_elements():
    check_split([7, 2, 9, 5, 1], [7, 2, 9], [5, 1])


def test_split_short_lists():
    check_split([7, 2], [7], [2])
    check_split([7], [7], [])
    check_split([], [], [])


def test_split_many_elements():
    check_split(list(range(100)), list(range(50)), list(range(50, 100)))
