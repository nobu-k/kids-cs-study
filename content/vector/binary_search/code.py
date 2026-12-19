def binary_search(self, value: int) -> int | None:
    """Returns the index of an element equal to `value`, or None.

    The elements must be in ascending order.
    """
    #: begin
    low = 0
    high = self._length
    while low < high:
        middle = (low + high) // 2
        if self[middle] < value:
            low = middle + 1
        elif value < self[middle]:
            high = middle
        else:
            return middle
    return None
    #: end
