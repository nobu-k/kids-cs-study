def swap(self, i: int, j: int) -> None:
    """Exchanges the elements at the indices `i` and `j`."""
    self._check_index(i)
    self._check_index(j)
    #: begin
    first = self._buffer[i]
    self._buffer[i] = self._buffer[j]
    self._buffer[j] = first
    #: end
