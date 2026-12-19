def reverse(self) -> None:
    """Reverses the order of the elements."""
    #: begin
    for i in range(self._length // 2):
        self.swap(i, self._length - 1 - i)
    #: end
