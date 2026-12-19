def push(self, value: int) -> None:
    """Adds `value` after the last element."""
    #: begin
    if self._length == len(self._buffer):
        self._grow()
    self._buffer[self._length] = value
    self._length += 1
    #: end
