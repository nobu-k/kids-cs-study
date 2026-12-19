def push_front(self, value: int) -> None:
    """Adds `value` before the first element."""
    #: begin
    if self._length == len(self._buffer):
        self._grow()
    self._front = (self._front - 1) % len(self._buffer)
    self._buffer[self._front] = value
    self._length += 1
    #: end
