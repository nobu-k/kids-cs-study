#: show
class MinHeap:
    """A binary heap: the smallest element is always the first to leave."""

    #: baseline Field _items, constructor, len(h), peek()
    def __init__(self) -> None:
        """Creates an empty heap."""
        # A tree in a list: the children of the element at position i are at the
        # positions 2 * i + 1 and 2 * i + 2. No element is smaller than its parent.
        self._items: list[int] = []

    def __len__(self) -> int:
        """`len(h)`: returns the number of elements."""
        return len(self._items)

    def peek(self) -> int:
        """Returns the smallest element. Raises IndexError if the heap is empty."""
        return self._items[0]

    #: sections
