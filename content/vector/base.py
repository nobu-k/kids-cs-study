#: provided RawArray: a fixed number of slots, the only storage the vector may use
class RawArray:
    """A fixed number of slots in memory, like an array in C.

    `array[i]` reads a slot, `array[i] = value` writes it, and `len(array)` is
    the number of slots. Slots cannot be added or removed. An empty slot holds
    None.
    """

    def __init__(self, size):
        self._slots = [None] * size

    def __len__(self):
        return len(self._slots)

    def __getitem__(self, index):
        self._check(index)
        return self._slots[index]

    def __setitem__(self, index, value):
        self._check(index)
        self._slots[index] = value

    def _check(self, index):
        if not 0 <= index < len(self._slots):
            raise IndexError(f"there is no slot {index}: the array has {len(self._slots)} slots")


#: show
class Vector:
    """A variable-length array."""

    #: baseline Fields _buffer and _length, constructor, len(v), v[i]
    def __init__(self):
        """Creates an empty vector, with room for 4 elements."""
        # The elements are in the first `_length` slots. The other slots are empty.
        self._buffer = RawArray(4)
        self._length = 0

    def __len__(self):
        """`len(v)`: returns the number of elements."""
        return self._length

    def __getitem__(self, index):
        """`v[index]`: returns the element at `index`."""
        self._check_index(index)
        return self._buffer[index]

    def __setitem__(self, index, value):
        """`v[index] = value`: replaces the element at `index`."""
        self._check_index(index)
        self._buffer[index] = value

    def _check_index(self, index):
        """Raises IndexError unless there is an element at `index`."""
        if not 0 <= index < self._length:
            raise IndexError(f"there is no element {index}: the length is {self._length}")

    #: sections
