def replace(self, value: int) -> int:
    """Removes the smallest element, adds `value` and returns the removed one.

    The heap must not be empty.
    """
    #: begin
    smallest = self._items[0]
    self._items[0] = value
    self._sift_down(0)
    return smallest
    #: end
