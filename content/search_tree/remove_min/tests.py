def test_remove_min_without_children():
    t = sample()
    check_equal("t.remove_min()", t.remove_min(), 1)
    check_tree(t, "5(2(-, 3), 8(7, 9))")


def test_remove_min_with_a_right_child():
    t = tree(Node(5, Node(1, None, Node(3, Node(2))), Node(8)))
    check_equal("t.remove_min()", t.remove_min(), 1)
    check_tree(t, "5(3(2, -), 8)")


def test_remove_the_root():
    t = tree(Node(5, None, Node(8, Node(7), Node(9))))
    check_equal("t.remove_min()", t.remove_min(), 5)
    check_tree(t, "8(7, 9)")


def test_remove_all_elements():
    t = sample()
    for value in [1, 2, 3, 5, 7, 8, 9]:
        check_equal("t.remove_min()", t.remove_min(), value)
    check_tree(t, "-")


def test_remove_min_from_an_empty_tree():
    t = SearchTree()
    check_raises("t.remove_min()", IndexError, lambda: t.remove_min())
