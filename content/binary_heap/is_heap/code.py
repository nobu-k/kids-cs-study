def _is_heap(self) -> bool:
    """Returns True if no element is smaller than its parent."""
    #: begin
    for i in range(1, len(self._items)):
        if self._items[i] < self._items[(i - 1) // 2]:
            return False
    return True
    #: end
