def remove(self, position: int) -> int:
    """Removes the element at `position` and returns it.

    Raises IndexError if there is no such element.
    """
    if position == 0:
        return self.pop_front()
    #: begin
    before = self._node_at(position - 1)
    if before is None or before.next is None:
        raise IndexError("the list is too short")
    value = before.next.value
    before.next = before.next.next
    return value
    #: end
