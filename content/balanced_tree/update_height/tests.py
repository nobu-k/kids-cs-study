def check(root: Node, expected: int) -> None:
    root.height = 99  # wrong on purpose
    BalancedTree()._update_height(root)
    check_equal(f"the height of {shape(root)}", root.height, expected)


def test_no_children():
    check(node(5), 1)


def test_one_child():
    check(node(5, node(2)), 2)
    check(node(5, None, node(8)), 2)


def test_two_children_with_the_same_height():
    check(node(5, node(2), node(8)), 2)


def test_two_children_with_different_heights():
    check(node(5, node(2, node(1)), node(8)), 3)
    check(node(5, node(2), node(8, None, node(9))), 3)


def test_use_the_stored_heights():
    root = node(5, node(2), node(8))
    root.left.height = 10
    BalancedTree()._update_height(root)
    check_equal("the height when the left child says it has the height 10", root.height, 11)
