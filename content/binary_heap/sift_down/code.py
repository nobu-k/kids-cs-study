def _sift_down(self, position: int) -> None:
    """Swaps the element at `position` with its smaller child while that is smaller."""
    #: begin
    items = self._items
    while 2 * position + 1 < len(items):
        child = 2 * position + 1
        if child + 1 < len(items) and items[child + 1] < items[child]:
            child += 1
        if items[position] <= items[child]:
            return
        items[position], items[child] = items[child], items[position]
        position = child
    #: end
