def _grow(self) -> None:
    """Doubles the capacity and keeps the elements."""
    #: begin
    buffer = RawArray(2 * len(self._buffer))
    for i in range(self._length):
        buffer[i] = self._buffer[i]
    self._buffer = buffer
    #: end
