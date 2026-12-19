def insert(self, position: int, value: int) -> None:
    """Inserts `value` so that it is at `position` afterwards.

    Moves the elements before or behind it, whichever are fewer. Raises
    IndexError if `position` is greater than `len(d)`.
    """
    if not 0 <= position <= self._length:
        raise IndexError(f"cannot insert at position {position}")
    #: begin
    if position < self._length - position:
        self.push_front(value)
        for i in range(position):
            self._swap(i, i + 1)
    else:
        self.push_back(value)
        for i in range(self._length - 1, position, -1):
            self._swap(i, i - 1)
    #: end

def _swap(self, i: int, j: int) -> None:
    """Swaps the elements at the positions `i` and `j`."""
    a, b = self._slot(i), self._slot(j)
    self._buffer[a], self._buffer[b] = self._buffer[b], self._buffer[a]
