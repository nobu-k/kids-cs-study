def push(self, value: int) -> None:
    """Adds `value`."""
    self._items.append(value)
    self._sift_up(len(self._items) - 1)

def _sift_up(self, position: int) -> None:
    """Swaps the element at `position` with its parent while it is smaller."""
    #: begin
    items = self._items
    while position > 0:
        parent = (position - 1) // 2
        if items[parent] <= items[position]:
            return
        items[parent], items[position] = items[position], items[parent]
        position = parent
    #: end
