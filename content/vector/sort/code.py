def sort(self) -> None:
    """Sorts the elements in ascending order."""
    self._sort_range(0, self._length)

def _sort_range(self, low: int, high: int) -> None:
    """Sorts the elements from `low` up to, but not including, `high`."""
    #: begin
    if high - low < 2:
        return
    middle = self._partition(low, high)
    self._sort_range(low, middle)
    self._sort_range(middle + 1, high)
    #: end
