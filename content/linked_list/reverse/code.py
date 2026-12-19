def reverse(self) -> None:
    """Reverses the order of the elements."""
    #: begin
    reversed_head = None
    node = self._head
    while node is not None:
        rest = node.next
        node.next = reversed_head
        reversed_head = node
        node = rest
    self._head = reversed_head
    #: end
