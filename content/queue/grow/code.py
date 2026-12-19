def _grow(self) -> None:
    """Doubles the capacity and moves the first element to slot 0."""
    #: begin
    buffer = RawArray(2 * len(self._buffer))
    for i in range(self._length):
        buffer[i] = self._buffer[(self._front + i) % len(self._buffer)]
    self._buffer = buffer
    self._front = 0
    #: end
