def test_one_element():
    check_equal("t.level_order()", tree(Node(5)).level_order(), [5])


def test_full_levels():
    check_equal("t.level_order()", sample().level_order(), [5, 2, 8, 1, 3, 7, 9])


def test_missing_children():
    t = tree(Node(5, Node(3, Node(1, None, Node(2))), Node(7, None, Node(9, Node(8)))))
    check_equal("t.level_order()", t.level_order(), [5, 3, 7, 1, 9, 2, 8])


def test_empty_tree():
    check_equal("t.level_order()", SearchTree().level_order(), [])
