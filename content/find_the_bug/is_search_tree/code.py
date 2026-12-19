class Node:
    def __init__(self, value, left=None, right=None):
        self.value = value
        self.left = left
        self.right = right


SMALLEST = float("-inf")
LARGEST = float("inf")


def is_search_tree(node, low=SMALLEST, high=LARGEST):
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
