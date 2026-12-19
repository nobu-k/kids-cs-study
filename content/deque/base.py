#: include ../shared/raw_array.py


#: show
class Deque:
    """A double-ended queue: elements can be added and removed at both ends."""

    #: baseline Fields _buffer, _front and _length, constructor, len(d)
    def __init__(self) -> None:
        """Creates an empty deque, with room for 4 elements."""
        self._buffer = RawArray(4)
        # The slot of the first element. The others follow it. After the last
        # slot, they continue in slot 0.
        self._front = 0
        self._length = 0

    def __len__(self) -> int:
        """`len(d)`: returns the number of elements."""
        return self._length

    #: provided As in the queue: push_back(value), pop_front(), _grow()
    def push_back(self, value: int) -> None:
        """Adds `value` after the last element."""
        if self._length == len(self._buffer):
            self._grow()
        slot = (self._front + self._length) % len(self._buffer)
        self._buffer[slot] = value
        self._length += 1

    def pop_front(self) -> int:
        """Removes the first element and returns it.

        Raises IndexError if the deque is empty.
        """
        if self._length == 0:
            raise IndexError("the deque is empty")
        value = self._buffer[self._front]
        self._buffer[self._front] = None
        self._front = (self._front + 1) % len(self._buffer)
        self._length -= 1
        return value

    def _grow(self) -> None:
        """Doubles the capacity and moves the first element to slot 0."""
        buffer = RawArray(2 * len(self._buffer))
        for i in range(self._length):
            buffer[i] = self._buffer[(self._front + i) % len(self._buffer)]
        self._buffer = buffer
        self._front = 0

    #: sections
