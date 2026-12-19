def get(self, position: int) -> int:
    """Returns the element at `position`. The first element has the position 0.

    Raises IndexError if there is no such element.
    """
    if not 0 <= position < self._length:
        raise IndexError(f"there is no element {position}")
    return self._buffer[self._slot(position)]

def _slot(self, position: int) -> int:
    """Returns the slot of the element at `position`."""
    #: begin
    return (self._front + position) % len(self._buffer)
    #: end
