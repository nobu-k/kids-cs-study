def check(before: Node, expected: str) -> None:
    what = f"{shape(before)} after the rotation"
    check_node(what, BalancedTree()._rotate_left(before), expected)


def test_rotate_three_nodes():
    check(node(3, None, node(6, None, node(8))), "6(3, 8)")


def test_rotate_five_nodes():
    check(node(3, node(2), node(6, node(5), node(8))), "6(3(2, 5), 8)")


def test_rotate_two_nodes():
    check(node(3, None, node(6)), "6(3, -)")


def test_the_middle_tree_moves_as_a_whole():
    check(node(3, None, node(8, node(6, node(5), node(7)), node(9))), "8(3(-, 6(5, 7)), 9)")
