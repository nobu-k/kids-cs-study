def sort(self) -> None:
    """Sorts the elements in ascending order."""
    #: begin
    if self._head is None or self._head.next is None:
        return
    second_half = self.split()
    self.sort()
    second_half.sort()
    self.merge(second_half)
    #: end
