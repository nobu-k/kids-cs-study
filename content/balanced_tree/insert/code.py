def insert(self, value: int) -> None:
    """Adds `value`. Does nothing if it is in the tree already."""
    self._root = self._insert_into(self._root, value)

def _insert_into(self, node: Node | None, value: int) -> Node:
    """Adds `value` to the tree below `node`, which is None if the tree is empty.

    Returns the root of the changed tree, which is balanced.
    """
    #: begin
    if node is None:
        return Node(value)
    if value < node.value:
        node.left = self._insert_into(node.left, value)
    elif value > node.value:
        node.right = self._insert_into(node.right, value)
    return self._rebalance(node)
    #: end
