def test_heapify_a_few_elements():
    h = MinHeap.from_list([9, 7, 5, 2, 8, 1])
    check_equal("the items", h._items, [1, 2, 5, 7, 8, 9])


def test_heapify_falling_elements():
    h = MinHeap.from_list(list(range(20, 0, -1)))
    check_equal("len(h)", len(h), 20)
    check_order(h)


def test_heapify_a_heap_changes_nothing():
    h = MinHeap.from_list([1, 3, 2, 7, 4])
    check_equal("the items", h._items, [1, 3, 2, 7, 4])


def test_heapify_one_or_no_element():
    check_equal("the items", MinHeap.from_list([7])._items, [7])
    check_equal("the items", MinHeap.from_list([])._items, [])


def test_heapify_different_lengths():
    for length in range(2, 70):
        items = [(i * 37) % 101 for i in range(length)]
        h = MinHeap.from_list(items)
        check_order(h)
        check_equal("the items (sorted by the test)", sorted(h._items), sorted(items))
