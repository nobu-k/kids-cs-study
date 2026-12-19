def peek(self) -> int:
    """Returns the element at the front without removing it.

    Raises IndexError if the queue is empty.
    """
    #: begin
    if self._length == 0:
        raise IndexError("the queue is empty")
    return self._buffer[self._front]
    #: end
