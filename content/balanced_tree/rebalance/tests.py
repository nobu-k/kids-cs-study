def check(before: Node, expected: str) -> None:
    what = f"{shape(before)} after _rebalance"
    check_node(what, BalancedTree()._rebalance(before), expected)


def test_balanced_trees_stay_as_they_are():
    check(node(5), "5")
    check(node(5, node(2)), "5(2, -)")
    check(node(5, node(2), node(8, None, node(9))), "5(2, 8(-, 9))")


def test_update_the_height_of_a_balanced_tree():
    root = node(5, node(2), node(8))
    root.height = 99  # wrong on purpose
    check(root, "5(2, 8)")


def test_left_side_too_high():
    check(node(8, node(5, node(3))), "5(3, 8)")


def test_right_side_too_high():
    check(node(3, None, node(6, None, node(8))), "6(3, 8)")


def test_inner_part_of_the_left_side_too_high():
    check(node(8, node(5, None, node(6))), "6(5, 8)")


def test_inner_part_of_the_right_side_too_high():
    check(node(3, None, node(8, node(6))), "6(3, 8)")


def test_both_parts_of_the_child_have_the_same_height():
    check(node(8, node(5, node(3), node(6))), "5(3, 8(6, -))")
    check(node(3, None, node(6, node(5), node(8))), "6(3(-, 5), 8)")


def test_larger_trees():
    left = node(4, node(2), node(6, node(5), node(7)))
    check(node(8, left, node(9)), "6(4(2, 5), 8(7, 9))")
    right = node(6, node(4, node(3), node(5)), node(8))
    check(node(2, node(1), right), "4(2(1, 3), 6(5, 8))")
