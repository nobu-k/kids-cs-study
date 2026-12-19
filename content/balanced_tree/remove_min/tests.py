def test_remove_min_without_rotations():
    t = tree(node(5, node(2, node(1)), node(8)))
    check_equal("t.remove_min()", t.remove_min(), 1)
    check_node("the tree", t._root, "5(2, 8)")


def test_remove_min_with_a_right_child():
    t = tree(node(5, node(2, None, node(3)), node(8)))
    check_equal("t.remove_min()", t.remove_min(), 2)
    check_node("the tree", t._root, "5(3, 8)")


def test_remove_min_with_a_rotation():
    t = tree(node(2, node(1), node(4, node(3), node(5))))
    check_equal("t.remove_min()", t.remove_min(), 1)
    check_node("the tree", t._root, "4(2(-, 3), 5)")


def test_remove_all_elements():
    # 1 to 31 in a tree in which all levels are full
    def full(low: int, high: int) -> Node | None:
        middle = (low + high) // 2
        return node(middle, full(low, middle - 1), full(middle + 1, high)) if low <= high else None

    t = tree(full(1, 31))
    for value in range(1, 32):
        check_equal("t.remove_min()", t.remove_min(), value)
        check_balance(t._root)
    check_node("the tree", t._root, "-")


def test_remove_min_from_an_empty_tree():
    t = BalancedTree()
    check_raises("t.remove_min()", IndexError, lambda: t.remove_min())
