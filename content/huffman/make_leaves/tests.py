def check(counts: dict[str, int], expected: list[tuple[int, int, str]]) -> None:
    heap = make_leaves(counts)
    items = []
    while len(heap) > 0:
        count, number, tree = heap.pop()
        items.append((count, number, describe(tree)))
    check_equal(f"the items of make_leaves({counts}), the smallest one first", items, expected)


def test_different_counts():
    check({"a": 5, "b": 1, "c": 3}, [(1, 1, "b"), (3, 2, "c"), (5, 0, "a")])


def test_equal_counts():
    check({"a": 1, "b": 1, "c": 1}, [(1, 0, "a"), (1, 1, "b"), (1, 2, "c")])


def test_the_order_of_the_dictionary_does_not_matter():
    check({"c": 1, "a": 1, "b": 1}, [(1, 0, "a"), (1, 1, "b"), (1, 2, "c")])
