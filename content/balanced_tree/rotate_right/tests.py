def check(before: Node, expected: str) -> None:
    what = f"{shape(before)} after the rotation"
    check_node(what, BalancedTree()._rotate_right(before), expected)


def test_rotate_three_nodes():
    check(node(8, node(5, node(3))), "5(3, 8)")


def test_rotate_five_nodes():
    check(node(8, node(5, node(3), node(6)), node(9)), "5(3, 8(6, 9))")


def test_rotate_two_nodes():
    check(node(8, node(5)), "5(-, 8)")


def test_the_middle_tree_moves_as_a_whole():
    check(node(8, node(4, node(3), node(6, node(5), node(7)))), "4(3, 8(6(5, 7), -))")
