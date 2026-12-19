def index_of(self, value: int) -> int | None:
    """Returns the index of the first element equal to `value`, or None."""
    #: begin
    for i in range(self._length):
        if self[i] == value:
            return i
    return None
    #: end
