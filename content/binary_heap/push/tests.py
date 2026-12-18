def test_push_an_element_that_rises_to_the_top():
    h = heap_with([2, 3, 5, 7, 4])
    h.push(1)
    check_equal("the items", h._items, [1, 3, 2, 7, 4, 5])


def test_push_an_element_that_rises_one_level():
    h = heap_with([1, 3, 5, 7, 4])
    h.push(2)
    check_equal("the items", h._items, [1, 3, 2, 7, 4, 5])


def test_push_an_element_that_stays():
    h = heap_with([1, 3, 2])
    h.push(8)
    check_equal("the items", h._items, [1, 3, 2, 8])


def test_push_an_equal_element():
    h = heap_with([1, 3, 2])
    h.push(3)
    check_equal("the items", h._items, [1, 3, 2, 3])


def test_push_many_elements():
    h = MinHeap()
    smallest = 101
    for i in range(101):
        value = (i * 37 + 50) % 101
        smallest = min(smallest, value)
        h.push(value)
        check_order(h)
        check_equal("h.peek()", h.peek(), smallest)
    check_equal("len(h)", len(h), 101)
