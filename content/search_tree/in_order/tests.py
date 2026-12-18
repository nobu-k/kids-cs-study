def test_one_element():
    check_equal("t.in_order()", tree(Node(5)).in_order(), [5])


def test_three_elements():
    check_equal("t.in_order()", tree(Node(5, Node(2), Node(8))).in_order(), [2, 5, 8])


def test_several_levels():
    check_equal("t.in_order()", sample().in_order(), [1, 2, 3, 5, 7, 8, 9])


def test_missing_children():
    t = tree(Node(5, Node(1, None, Node(3)), Node(8, Node(6, None, Node(7)))))
    check_equal("t.in_order()", t.in_order(), [1, 3, 5, 6, 7, 8])


def test_empty_tree():
    t = SearchTree()
    check_equal("t.in_order()", t.in_order(), [])
