def test_sort_a_heap():
    h = heap_with([1, 3, 2, 7])
    check_equal("h.into_sorted()", h.into_sorted(), [1, 2, 3, 7])
    check_equal("len(h)", len(h), 0)


def test_sort_equal_elements():
    h = heap_with([1, 1, 2, 2, 1])
    check_equal("h.into_sorted()", h.into_sorted(), [1, 1, 1, 2, 2])


def test_sort_an_empty_heap():
    check_equal("h.into_sorted()", MinHeap().into_sorted(), [])


def test_sort_many_elements():
    h = MinHeap()
    for i in range(101):
        h.push((i * 37) % 101)
    result = h.into_sorted() or []
    check_equal("the number of elements", len(result), 101)
    for i, value in enumerate(result):
        check_equal(f"the element at position {i}", value, i)
