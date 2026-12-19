def push_back(self, value: int) -> None:
    """Adds `value` after the last element."""
    #: begin
    new_node = Node(value, None)
    if self._head is None:
        self._head = new_node
        return
    last = self._head
    while last.next is not None:
        last = last.next
    last.next = new_node
    #: end
