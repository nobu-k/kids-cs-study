def check(node: Node, left: str, key: int, right: str) -> None:
    what = f"split({text_of(node)})"
    middle, new = split(node)
    check_equal(f"the key that {what} returns", middle, key)
    check_equal("the left node", text_of(node), left)
    check_equal("the right node", text_of(new), right)


def test_a_leaf():
    check(Node([10, 20, 30, 40, 50]), "(10 20)", 30, "(40 50)")


def test_with_children():
    leaves = [Node([number]) for number in (5, 15, 25, 35, 45, 55)]
    node = Node([10, 20, 30, 40, 50], leaves)
    check(node, "(10 20 | (5) (15) (25))", 30, "(40 50 | (35) (45) (55))")
