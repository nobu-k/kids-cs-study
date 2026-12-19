def remove(self, value: int) -> None:
    """Removes `value`. Does nothing if it is not in the tree."""
    self._root = self._remove_from(self._root, value)

def _remove_from(self, node: Node | None, value: int) -> Node | None:
    """Removes `value` from the tree below `node`, which may be None.

    Returns the root of the changed tree.
    """
    #: begin
    if node is None:
        return None
    if value == node.value:
        return self._remove_root(node)
    if value < node.value:
        node.left = self._remove_from(node.left, value)
    else:
        node.right = self._remove_from(node.right, value)
    return node
    #: end
