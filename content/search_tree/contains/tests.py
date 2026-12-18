def test_contains_all_elements():
    t = sample()
    for value in [1, 2, 3, 5, 7, 8, 9]:
        check_equal(f"t.contains({value})", t.contains(value), True)


def test_contains_nothing_else():
    t = sample()
    for value in [0, 4, 6, 10]:
        check_equal(f"t.contains({value})", t.contains(value), False)


def test_empty_tree():
    check_equal("t.contains(5)", SearchTree().contains(5), False)


def test_search_only_on_one_side():
    # This is not a correct search tree: the 9 is on the wrong side.
    t = tree(Node(5, Node(9), Node(8)))
    check_equal("t.contains(9) when it is on the wrong side", t.contains(9), False)
