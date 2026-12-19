def pop_front(self) -> int:
    """Removes the first element and returns it.

    Raises IndexError if the list is empty.
    """
    #: begin
    if self._head is None:
        raise IndexError("the list is empty")
    value = self._head.value
    self._head = self._head.next
    return value
    #: end
