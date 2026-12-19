# Functions used by the tests.
def node(value: int, left: Node | None = None, right: Node | None = None) -> Node:
    """Creates a node with the right height."""
    result = Node(value)
    result.left = left
    result.right = right
    heights = [child.height for child in (left, right) if child is not None]
    result.height = 1 + max(heights, default=0)
    return result


def tree(root: Node) -> BalancedTree:
    """Creates a balanced tree with the given nodes."""
    result = BalancedTree()
    result._root = root
    return result


def shape(node: Node | None) -> str:
    """Describes a tree: 5(2, 8) is a 5 with the children 2 and 8."""
    if node is None:
        return "-"
    if node.left is None and node.right is None:
        return str(node.value)
    return f"{node.value}({shape(node.left)}, {shape(node.right)})"


def check_heights(node: Node | None) -> int:
    """Checks the heights stored in all nodes and returns the height of the tree."""
    if node is None:
        return 0
    height = 1 + max(check_heights(node.left), check_heights(node.right))
    check_equal(f"the height stored in {shape(node)}", node.height, height)
    return height


def check_node(what: str, node: Node | None, expected: str) -> None:
    """Checks the shape and the heights of the tree below `node`."""
    check_equal(what, shape(node), expected)
    check_heights(node)


def check_balance(node: Node | None) -> None:
    """Checks that no node has a side that is more than one level higher than the other."""
    if node is not None:
        left, right = check_heights(node.left), check_heights(node.right)
        if abs(left - right) > 1:
            raise CheckFailed(f"the sides of {node.value} have the heights {left} and {right}")
        check_balance(node.left)
        check_balance(node.right)


def elements(node: Node | None) -> list[int]:
    """Returns the elements in order."""
    return [] if node is None else elements(node.left) + [node.value] + elements(node.right)
