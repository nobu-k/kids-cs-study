def test_remove_a_node_without_children():
    t = sample()
    t.remove(3)
    check_tree(t, "5(2(1, -), 8(7, 9))")


def test_remove_a_node_with_one_child():
    t = tree(Node(5, Node(2, Node(1)), Node(8, None, Node(9))))
    t.remove(2)
    check_tree(t, "5(1, 8(-, 9))")
    t.remove(8)
    check_tree(t, "5(1, 9)")


def test_remove_a_node_with_two_children():
    t = sample()
    t.remove(5)
    check_tree(t, "7(2(1, 3), 8(-, 9))")
    t.remove(2)
    check_tree(t, "7(3(1, -), 8(-, 9))")


def test_remove_the_last_element():
    t = tree(Node(5))
    t.remove(5)
    check_tree(t, "-")


def test_remove_an_element_that_is_not_there():
    t = sample()
    t.remove(4)
    check_tree(t, "5(2(1, 3), 8(7, 9))")


def test_remove_many_elements():
    t = SearchTree()
    for i in range(101):
        t.insert((i * 37) % 101)
    for value in range(0, 101, 2):
        t.remove(value)
    check_equal("the elements", t.in_order(), list(range(1, 101, 2)))
