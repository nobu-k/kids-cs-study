def _lower_right(self, node: Node) -> Node:
    """The mirror image of _lower_left, for a right side that is too high."""
    if self._height(node.right.right) < self._height(node.right.left):
        node.right = self._rotate_right(node.right)
    return self._rotate_left(node)

def _rebalance(self, node: Node) -> Node:
    """Updates the height of `node` and repairs it if one side is too high.

    The sides may differ by two levels at most. Returns the root of the balanced
    tree.
    """
    #: begin
    self._update_height(node)
    if self._height(node.left) > self._height(node.right) + 1:
        return self._lower_left(node)
    if self._height(node.right) > self._height(node.left) + 1:
        return self._lower_right(node)
    return node
    #: end
