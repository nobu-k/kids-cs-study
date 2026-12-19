def truncate(self, length: int) -> None:
    """Keeps the first `length` elements and drops the others.

    Does nothing if the vector is not longer than `length`.
    """
    #: begin
    while self._length > length:
        self._length -= 1
        self._buffer[self._length] = None
    #: end
