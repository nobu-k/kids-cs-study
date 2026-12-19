def describe(node: Node | None) -> str:
    """Returns the tree as text: the value, and the two sides in brackets."""
    if node is None:
        return "-"
    if node.left is None and node.right is None:
        return str(node.value)
    return f"{node.value}({describe(node.left)} {describe(node.right)})"


def check(tree: Node | None, expected: bool) -> None:
    check_equal(f"is_search_tree({describe(tree)})", is_search_tree(tree), expected)


def test_an_empty_tree():
    check(None, True)


def test_a_search_tree():
    check(Node(5, Node(3, Node(1), Node(4)), Node(8, Node(7), Node(9))), True)


def test_a_wrong_child():
    check(Node(5, Node(6), Node(8)), False)
    check(Node(5, Node(3), Node(2)), False)


def test_a_small_number_on_the_right_side():
    check(Node(5, Node(3), Node(8, Node(4), Node(9))), False)


def test_a_large_number_on_the_left_side():
    check(Node(5, Node(3, Node(1), Node(6)), Node(8)), False)
