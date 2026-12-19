def check(values: list[int], expected: str) -> None:
    t = BalancedTree.from_sorted(values)
    check_node(f"the tree from {values}", t._root, expected)


def test_full_trees():
    check([5], "5")
    check([2, 5, 8], "5(2, 8)")
    check([1, 2, 3, 4, 5, 6, 7], "4(2(1, 3), 6(5, 7))")


def test_other_numbers_of_elements():
    check([2, 5], "5(2, -)")
    check([1, 2, 3, 4], "3(2(1, -), 4)")
    check([1, 2, 3, 4, 5], "3(2(1, -), 5(4, -))")


def test_no_elements():
    check([], "-")


def test_many_elements():
    t = BalancedTree.from_sorted(list(range(1000)))
    check_balance(t._root)
    check_equal("the height", check_heights(t._root), 10)
    check_equal("the number of elements", len(elements(t._root)), 1000)
