def remove(self, position):
    """Removes the element at `position` and returns it.

    Raises IndexError if there is no such element.
    """
    #: begin
    if position == 0 and self._head is not None:
        value = self._head.value
        self._head = self._head.next
        return value
    before = self._head
    while before is not None and position > 1:
        before = before.next
        position -= 1
    if before is None or before.next is None:
        raise IndexError("the list is too short")
    value = before.next.value
    before.next = before.next.next
    return value
    #: end
