def test_height_of_an_empty_tree():
    check_equal("t.height()", SearchTree().height(), 0)


def test_height_of_one_node():
    check_equal("t.height()", tree(Node(5)).height(), 1)


def test_height_of_a_full_tree():
    check_equal("t.height()", sample().height(), 3)


def test_height_when_one_side_is_higher():
    left = tree(Node(5, Node(3, Node(2, Node(1))), Node(8)))
    check_equal("t.height() when the left side is higher", left.height(), 4)
    right = tree(Node(5, Node(3), Node(7, None, Node(8))))
    check_equal("t.height() when the right side is higher", right.height(), 3)


def test_height_of_a_tree_that_is_a_list():
    t = tree(Node(1, None, Node(2, None, Node(3, None, Node(4)))))
    check_equal("t.height()", t.height(), 4)
