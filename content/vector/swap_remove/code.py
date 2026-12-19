def swap_remove(self, index: int) -> int:
    """Removes the element at `index` and returns it.

    The last element takes its place.
    """
    self._check_index(index)
    #: begin
    removed = self._buffer[index]
    self._length -= 1
    self._buffer[index] = self._buffer[self._length]
    self._buffer[self._length] = None
    return removed
    #: end
