class Node:
    def __init__(
        self, value: int, left: Node | None = None, right: Node | None = None
    ) -> None:
        self.value = value
        self.left = left
        self.right = right


SMALLEST = float("-inf")
LARGEST = float("inf")


def is_search_tree(node: Node | None, low: float = SMALLEST, high: float = LARGEST) -> bool:
    """Returns whether the tree is in order, and all its values are between `low` and `high`."""
    #: bug
    if node is None:
        return True
    if not low < node.value < high:
        return False
    return is_search_tree(node.left, SMALLEST, node.value) and is_search_tree(
        node.right, node.value, LARGEST
    )
    #: begin
    if node is None:
        return True
    if not low < node.value < high:
        return False
    return is_search_tree(node.left, low, node.value) and is_search_tree(
        node.right, node.value, high
    )
    #: end
