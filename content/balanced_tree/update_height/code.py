def _update_height(self, node: Node) -> None:
    """Sets the height of `node`, using the heights stored in its children."""
    #: begin
    node.height = 1 + max(self._height(node.left), self._height(node.right))
    #: end
