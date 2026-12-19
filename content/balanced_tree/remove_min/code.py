def remove_min(self) -> int:
    """Removes the smallest element and returns it.

    Raises IndexError if the tree is empty.
    """
    if self._root is None:
        raise IndexError("the tree is empty")
    value, self._root = self._take_min(self._root)
    return value

def _take_min(self, node: Node) -> tuple[int, Node | None]:
    """Removes the smallest element of the tree below `node`, which is not None.

    Returns the element and the root of the remaining tree, which is balanced.
    """
    #: begin
    if node.left is None:
        return node.value, node.right
    value, node.left = self._take_min(node.left)
    return value, self._rebalance(node)
    #: end
