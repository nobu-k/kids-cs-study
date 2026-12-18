def test_min_at_the_bottom():
    check_equal("t.min()", sample().min(), 1)


def test_min_with_a_right_child():
    t = tree(Node(5, Node(2, None, Node(3)), Node(8)))
    check_equal("t.min()", t.min(), 2)


def test_min_at_the_root():
    check_equal("t.min()", tree(Node(5, None, Node(8))).min(), 5)


def test_min_of_an_empty_tree():
    t = SearchTree()
    check_raises("t.min()", IndexError, lambda: t.min())
