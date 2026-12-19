def check_sort(values: list[int]) -> None:
    l = list_of(values)
    l.sort()
    check_equal(f"the elements of {values} after sorting", elements(l), sorted(values))


def test_sort_a_few_elements():
    check_sort([7, 2, 9, 5, 1])


def test_sort_two_elements():
    check_sort([2, 1])
    check_sort([1, 2])


def test_sort_equal_elements():
    check_sort([3, 1, 3, 2, 1])


def test_sort_short_lists():
    check_sort([])
    check_sort([7])


def test_sort_many_elements():
    values = [(i * 37) % 101 for i in range(101)]
    l = list_of(values)
    l.sort()
    for i, value in enumerate(elements(l)):
        check_equal(f"the element at position {i}", value, i)
