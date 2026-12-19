def _partition(self, low: int, high: int) -> int:
    """Rearranges the elements from `low` up to, but not including, `high`.

    The last of them is the pivot. Elements smaller than the pivot go to its
    left, the others to its right. Returns the new index of the pivot.
    """
    #: begin
    pivot = high - 1
    boundary = low
    for i in range(low, pivot):
        if self[i] < self[pivot]:
            self.swap(i, boundary)
            boundary += 1
    self.swap(boundary, pivot)
    return boundary
    #: end
