def height(self) -> int:
    """Returns the number of levels."""
    return self._height_of(self._root)

def _height_of(self, node: Node | None) -> int:
    """Returns the height of the tree below `node`, which may be None."""
    #: begin
    if node is None:
        return 0
    return 1 + max(self._height_of(node.left), self._height_of(node.right))
    #: end
