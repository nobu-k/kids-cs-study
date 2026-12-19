def _rotate_left(self, node: Node) -> Node:
    """Makes the right child of `node` the root, and returns it.

    `node` becomes the left child of the new root.
    """
    #: begin
    root = node.right
    node.right = root.left
    root.left = node
    self._update_height(node)
    self._update_height(root)
    return root
    #: end
