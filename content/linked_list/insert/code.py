def insert(self, position, value):
    """Inserts `value` so that it is at `position` afterwards.

    Raises IndexError if `position` is greater than the length.
    """
    #: begin
    if position == 0:
        self._head = Node(value, self._head)
        return
    before = self._head
    while before is not None and position > 1:
        before = before.next
        position -= 1
    if before is None:
        raise IndexError("the list is too short")
    before.next = Node(value, before.next)
    #: end
