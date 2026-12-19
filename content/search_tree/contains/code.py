def contains(self, value: int) -> bool:
    """Returns True if `value` is in the tree."""
    #: begin
    node = self._root
    while node is not None:
        if value == node.value:
            return True
        node = node.left if value < node.value else node.right
    return False
    #: end
