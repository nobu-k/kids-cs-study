def test_pop_returns_the_smallest_element():
    h = heap_with([1, 3, 2, 8, 4, 5, 7])
    check_equal("h.pop()", h.pop(), 1)
    check_equal("len(h)", len(h), 6)
    check_equal("the items", h._items, [2, 3, 5, 8, 4, 7])


def test_pop_until_the_heap_is_empty():
    h = heap_with([2, 5])
    check_equal("the first h.pop()", h.pop(), 2)
    check_equal("the second h.pop()", h.pop(), 5)
    check_equal("len(h)", len(h), 0)


def test_pop_from_an_empty_heap():
    h = MinHeap()
    check_raises("h.pop()", IndexError, lambda: h.pop())


def test_elements_come_out_in_order():
    h = MinHeap()
    for i in range(101):
        h.push((i * 37) % 101)
    for i in range(101):
        check_equal("h.pop()", h.pop(), i)
        check_order(h)
