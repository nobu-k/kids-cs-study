def tree_of(keys: list[int]) -> Node:
    root = Node([])
    for key in keys:
        root = insert(root, key)
    return root


def check(keys: list[int], expected: str) -> None:
    check_equal(f"the tree after inserting {keys}", text_of(tree_of(keys)), expected)


def test_into_a_leaf():
    check([30, 10, 20], "(10 20 30)")


def test_the_root_is_divided():
    check([10, 20, 30, 40, 50], "(30 | (10 20) (40 50))")


def test_a_leaf_is_divided():
    check([10, 20, 30, 40, 50, 60, 70, 80], "(30 60 | (10 20) (40 50) (70 80))")


def test_many_keys():
    keys = [number * 37 % 1000 for number in range(1000)]
    root = tree_of(keys)
    check_equal("Are all keys in the tree?", all(contains(root, key) for key in keys), True)
    depth, node = 1, root
    while node.children:
        depth, node = depth + 1, node.children[0]
    check_equal("Are at most 6 levels enough for 1000 keys?", depth <= 6, True)
