def retain(self, keep: Callable[[int], bool]) -> None:
    """Removes all elements for which `keep(element)` is false.

    The other elements stay in order.
    """
    #: begin
    kept = 0
    for i in range(self._length):
        if keep(self[i]):
            self.swap(kept, i)
            kept += 1
    self.truncate(kept)
    #: end
