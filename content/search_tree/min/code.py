def min(self) -> int:
    """Returns the smallest element. Raises IndexError if the tree is empty."""
    #: begin
    if self._root is None:
        raise IndexError("the tree is empty")
    node = self._root
    while node.left is not None:
        node = node.left
    return node.value
    #: end
