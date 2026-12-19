def enqueue(self, value: int) -> None:
    """Adds `value` at the back."""
    #: begin
    if self._length == len(self._buffer):
        self._grow()
    slot = (self._front + self._length) % len(self._buffer)
    self._buffer[slot] = value
    self._length += 1
    #: end
