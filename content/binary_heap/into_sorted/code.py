def into_sorted(self) -> list[int]:
    """Returns a list of all elements in ascending order.

    The heap is empty afterwards.
    """
    #: begin
    result = []
    while len(self._items) > 0:
        result.append(self.pop())
    return result
    #: end
