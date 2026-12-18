def _rebalance(self, node):
    """Updates the height of `node` and rotates if one side is too high.

    The sides may differ by two levels at most. Returns the root of the balanced
    tree.
    """
    #: begin
    self._update_height(node)
    if self._height(node.left) > self._height(node.right) + 1:
        if self._height(node.left.left) < self._height(node.left.right):
            node.left = self._rotate_left(node.left)
        return self._rotate_right(node)
    if self._height(node.right) > self._height(node.left) + 1:
        if self._height(node.right.right) < self._height(node.right.left):
            node.right = self._rotate_right(node.right)
        return self._rotate_left(node)
    return node
    #: end
