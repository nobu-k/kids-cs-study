def _lower_left(self, node: Node) -> Node:
    """Repairs a node whose left side is two levels higher than its right side.

    Returns the root of the balanced tree.
    """
    #: begin
    if self._height(node.left.left) < self._height(node.left.right):
        node.left = self._rotate_left(node.left)
    return self._rotate_right(node)
    #: end
