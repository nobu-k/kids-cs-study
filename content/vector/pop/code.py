def pop(self) -> int:
    """Removes the last element and returns it.

    Raises IndexError if the vector is empty.
    """
    #: begin
    if self._length == 0:
        raise IndexError("the vector is empty")
    self._length -= 1
    value = self._buffer[self._length]
    self._buffer[self._length] = None
    return value
    #: end
