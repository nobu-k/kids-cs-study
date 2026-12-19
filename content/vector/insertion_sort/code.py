def insertion_sort(self) -> None:
    """Sorts the elements in ascending order."""
    #: begin
    for i in range(1, self._length):
        j = i
        while j > 0 and self[j] < self[j - 1]:
            self.swap(j, j - 1)
            j -= 1
    #: end
