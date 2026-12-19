def _remove_root(self, node: Node) -> Node | None:
    """Removes the element of `node` from the tree below it.

    Returns the root of the remaining tree, or None if nothing is left.
    """
    #: begin
    if node.left is None:
        return node.right
    if node.right is None:
        return node.left
    node.value, node.right = self._take_min(node.right)
    return node
    #: end
