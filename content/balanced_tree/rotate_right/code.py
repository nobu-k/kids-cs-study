def _rotate_right(self, node: Node) -> Node:
    """Makes the left child of `node` the root, and returns it.

    `node` becomes the right child of the new root.
    """
    #: begin
    root = node.left
    node.left = root.right
    root.right = node
    self._update_height(node)
    self._update_height(root)
    return root
    #: end
