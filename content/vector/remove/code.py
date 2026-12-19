def remove(self, index: int) -> int:
    """Removes the element at `index` and returns it.

    The elements after it move one position to the left.
    """
    self._check_index(index)
    #: begin
    removed = self._buffer[index]
    for i in range(index, self._length - 1):
        self._buffer[i] = self._buffer[i + 1]
    self._length -= 1
    self._buffer[self._length] = None
    return removed
    #: end
