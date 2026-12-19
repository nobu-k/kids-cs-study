def _node_at(self, position: int) -> Node | None:
    """Returns the node at `position`, or None if there is no such node."""
    #: begin
    node = self._head
    while node is not None and position > 0:
        node = node.next
        position -= 1
    return node
    #: end
