def insert(self, index: int, value: int) -> None:
    """Inserts `value` so that it becomes the element at `index`.

    The elements from `index` on move one position to the right.
    """
    if not 0 <= index <= self._length:
        raise IndexError(f"cannot insert at {index}: the length is {self._length}")
    #: begin
    if self._length == len(self._buffer):
        self._grow()
    for i in range(self._length, index, -1):
        self._buffer[i] = self._buffer[i - 1]
    self._buffer[index] = value
    self._length += 1
    #: end
