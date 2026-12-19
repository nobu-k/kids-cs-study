def dequeue(self) -> int:
    """Removes the element at the front and returns it.

    Raises IndexError if the queue is empty.
    """
    #: begin
    if self._length == 0:
        raise IndexError("the queue is empty")
    value = self._buffer[self._front]
    self._buffer[self._front] = None
    self._front = (self._front + 1) % len(self._buffer)
    self._length -= 1
    return value
    #: end
