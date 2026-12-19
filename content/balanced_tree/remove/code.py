def remove(self, value: int) -> None:
    """Removes `value`. Does nothing if it is not in the tree."""
    self._root = self._remove_from(self._root, value)

def _remove_root(self, node: Node) -> Node | None:
    """Removes the element of `node` as in the chapter Search tree. `node` may need a rotation."""
    if node.left is None:
        return node.right
    if node.right is None:
        return node.left
    node.value, node.right = self._take_min(node.right)
    return node

def _remove_from(self, node: Node | None, value: int) -> Node | None:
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
    else:
        node = self._remove_root(node)
    return None if node is None else self._rebalance(node)
    #: end
