def check(before: Node, expected: str) -> None:
    what = f"{shape(before)} after _lower_left"
    check_node(what, BalancedTree()._lower_left(before), expected)


def test_the_outer_part_is_too_high():
    check(node(8, node(5, node(3))), "5(3, 8)")


def test_the_inner_part_is_too_high():
    check(node(8, node(5, None, node(6))), "6(5, 8)")


def test_both_parts_of_the_child_have_the_same_height():
    check(node(8, node(5, node(3), node(6))), "5(3, 8(6, -))")


def test_larger_trees():
    left = node(5, node(3, node(2), node(4)), node(6))
    check(node(8, left, node(9)), "5(3(2, 4), 8(6, 9))")
    left = node(4, node(2), node(6, node(5), node(7)))
    check(node(8, left, node(9)), "6(4(2, 5), 8(7, 9))")
