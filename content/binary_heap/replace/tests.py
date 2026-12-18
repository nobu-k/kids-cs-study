def test_replace_by_a_larger_element():
    h = heap_with([1, 3, 2, 8, 4])
    check_equal("h.replace(6)", h.replace(6), 1)
    check_equal("the items", h._items, [2, 3, 6, 8, 4])


def test_replace_by_a_smaller_element():
    h = heap_with([1, 3, 2, 8, 4])
    check_equal("h.replace(0)", h.replace(0), 1)
    check_equal("the items", h._items, [0, 3, 2, 8, 4])


def test_replace_the_only_element():
    h = heap_with([7])
    check_equal("h.replace(2)", h.replace(2), 7)
    check_equal("the items", h._items, [2])


def test_find_the_three_largest_elements():
    numbers = [(i * 37) % 101 for i in range(101)]
    h = heap_with(sorted(numbers[:3]))
    for number in numbers[3:]:
        if number > h.peek():
            h.replace(number)
    check_equal("the three largest elements", sorted(h._items), [98, 99, 100])
