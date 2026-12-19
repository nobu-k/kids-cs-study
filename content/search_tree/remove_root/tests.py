def check(node: Node, expected: str) -> None:
    what = f"{shape(node)} after _remove_root"
    check_equal(what, shape(SearchTree()._remove_root(node)), expected)


def test_no_children():
    check(Node(5), "-")


def test_one_child():
    check(Node(5, Node(2, Node(1))), "2(1, -)")
    check(Node(5, None, Node(8, None, Node(9))), "8(-, 9)")


def test_two_children():
    check(Node(5, Node(2), Node(8)), "8(2, -)")


def test_the_smallest_element_is_deeper():
    check(Node(5, Node(2, Node(1), Node(3)), Node(8, Node(7), Node(9))), "7(2(1, 3), 8(-, 9))")


def test_the_smallest_element_has_a_child():
    check(Node(5, Node(2), Node(9, Node(6, None, Node(7)))), "6(2, 9(7, -))")
