#: include ../shared/raw_array.py


#: show
class Queue:
    """A queue: the element that was added first is the first to leave."""

    #: baseline Fields _buffer, _front and _length, constructor, len(q)
    def __init__(self) -> None:
        """Creates an empty queue, with room for 4 elements."""
        self._buffer = RawArray(4)
        # The slot of the first element. The others follow it. After the last
        # slot, they continue in slot 0.
        self._front = 0
        self._length = 0

    def __len__(self) -> int:
        """`len(q)`: returns the number of elements."""
        return self._length

    #: sections
