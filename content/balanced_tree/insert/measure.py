def insert_without_rebalancing(tree: BalancedTree, value: int) -> None:
    """Adds `value` as in a search tree that does not care about its height."""
    if tree._root is None:
        tree._root = Node(value)
        return
    node = tree._root
    while True:
        child = node.left if value < node.value else node.right
        if child is None:
            break
        node = child
    if value < node.value:
        node.left = Node(value)
    else:
        node.right = Node(value)


def balanced(count: int) -> float:
    def action() -> None:
        tree = BalancedTree()
        for value in range(count):
            tree.insert(value)

    return time_of(action)


def not_balanced(count: int) -> float:
    def action() -> None:
        tree = BalancedTree()
        for value in range(count):
            insert_without_rebalancing(tree, value)

    return time_of(action)


def measure_all() -> None:
    cases = {"with rebalancing": balanced, "without rebalancing": not_balanced}
    measure("Inserting 0 to n - 1 in ascending order", "n", [100, 250, 500, 1000, 1500], cases)
