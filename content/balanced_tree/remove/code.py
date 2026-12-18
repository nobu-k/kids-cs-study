def remove(self, value):
    """Removes `value`. Does nothing if it is not in the tree."""
    self._root = self._remove_from(self._root, value)

def _remove_from(self, node, value):
    """Removes `value` from the tree below `node`, which may be None.

    Returns the root of the changed tree, which is balanced.
    """
    #: begin
    if node is None:
        return None
    if value < node.value:
        node.left = self._remove_from(node.left, value)
    elif value > node.value:
        node.right = self._remove_from(node.right, value)
    elif node.left is None:
        return node.right
    elif node.right is None:
        return node.left
    else:
        node.value, node.right = self._take_min(node.right)
    return self._rebalance(node)
    #: end
