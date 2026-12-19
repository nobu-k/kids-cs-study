def pop_back(self) -> int:
    """Removes the last element and returns it.

    Raises IndexError if the deque is empty.
    """
    #: begin
    if self._length == 0:
        raise IndexError("the deque is empty")
    self._length -= 1
    slot = (self._front + self._length) % len(self._buffer)
    value = self._buffer[slot]
    self._buffer[slot] = None
    return value
    #: end
