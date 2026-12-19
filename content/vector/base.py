#: provided Import: Callable, the type of functions
from collections.abc import Callable


#: include ../shared/raw_array.py


#: show
class Vector:
    """A variable-length array."""

    #: baseline Fields _buffer and _length, constructor, len(v), v[i]
    def __init__(self) -> None:
        """Creates an empty vector, with room for 4 elements."""
        # The elements are in the first `_length` slots. The other slots are empty.
        self._buffer = RawArray(4)
        self._length = 0

    def __len__(self) -> int:
        """`len(v)`: returns the number of elements."""
        return self._length

    def __getitem__(self, index: int) -> int:
        """`v[index]`: returns the element at `index`."""
        self._check_index(index)
        return self._buffer[index]

    def __setitem__(self, index: int, value: int) -> None:
        """`v[index] = value`: replaces the element at `index`."""
        self._check_index(index)
        self._buffer[index] = value

    def _check_index(self, index: int) -> None:
        """Raises IndexError unless there is an element at `index`."""
        if not 0 <= index < self._length:
            raise IndexError(f"there is no element {index}: the length is {self._length}")

    #: sections
