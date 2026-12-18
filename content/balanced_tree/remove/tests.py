def test_remove_without_rotations():
    t = tree(node(4, node(2, node(1), node(3)), node(6, node(5), node(7))))
    t.remove(1)
    check_node("the tree without 1", t._root, "4(2(-, 3), 6(5, 7))")
    t.remove(2)
    check_node("the tree without 1 and 2", t._root, "4(3, 6(5, 7))")


def test_remove_a_node_with_two_children():
    t = tree(node(4, node(2, node(1), node(3)), node(6, node(5), node(7))))
    t.remove(4)
    check_node("the tree without 4", t._root, "5(2(1, 3), 6(-, 7))")


def test_remove_with_a_rotation():
    t = tree(node(5, node(3, node(2), node(4)), node(7)))
    t.remove(7)
    check_node("the tree without 7", t._root, "3(2, 5(4, -))")


def test_rotation_at_the_node_whose_element_is_replaced():
    t = tree(node(5, node(3, node(2), node(4)), node(7)))
    t.remove(5)
    check_node("the tree without 5", t._root, "3(2, 7(4, -))")


def test_remove_the_last_element():
    t = tree(node(5))
    t.remove(5)
    check_node("the tree", t._root, "-")


def test_remove_an_element_that_is_not_there():
    t = tree(node(5, node(2), node(8)))
    t.remove(4)
    check_node("the tree", t._root, "5(2, 8)")


def test_remove_many_elements():
    t = BalancedTree()
    for value in range(101):
        t.insert(value)
    for i in range(50):
        t.remove((i * 37) % 101)
        check_balance(t._root)
    expected = sorted((i * 37) % 101 for i in range(50, 101))
    check_equal("the elements", elements(t._root), expected)
