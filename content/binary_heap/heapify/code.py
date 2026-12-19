@classmethod
def from_list(cls, items: list[int]) -> MinHeap:
    """Creates a heap with the given elements, in any order."""
    heap = cls()
    heap._items = list(items)
    heap._heapify()
    return heap

def _heapify(self) -> None:
    """Puts the elements, which can be in any order, into the order of a heap."""
    #: begin
    for position in reversed(range(len(self._items) // 2)):
        self._sift_down(position)
    #: end
