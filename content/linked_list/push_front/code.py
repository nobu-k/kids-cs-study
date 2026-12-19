def push_front(self, value: int) -> None:
    """Adds `value` before the first element."""
    #: begin
    self._head = Node(value, self._head)
    #: end
