def _find_node(self, text: str) -> Node | None:
    """Returns the node that you reach with the letters of `text`, or None."""
    #: begin
    node = self._root
    for letter in text:
        node = node.children.get(letter)
        if node is None:
            return None
    return node
    #: end
