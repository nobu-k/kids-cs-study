def pop(self) -> int:
    """Removes the smallest element and returns it.

    Raises IndexError if the heap is empty.
    """
    #: begin
    if len(self._items) == 0:
        raise IndexError("the heap is empty")
    smallest = self._items[0]
    last = self._items.pop()
    if len(self._items) > 0:
        self._items[0] = last
        self._sift_down(0)
    return smallest
    #: end
