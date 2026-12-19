#: provided RawArray: a fixed number of slots, the only storage to use
from typing import Any


class RawArray:
    """A fixed number of slots in memory, like an array in C.

    `array[i]` reads a slot, `array[i] = value` writes it, and `len(array)` is
    the number of slots. Slots cannot be added or removed. An empty slot holds
    None.
    """

    def __init__(self, size: int) -> None:
        self._slots: list[Any] = [None] * size

    def __len__(self) -> int:
        return len(self._slots)

    def __getitem__(self, index: int) -> Any:
        self._check(index)
        return self._slots[index]

    def __setitem__(self, index: int, value: Any) -> None:
        self._check(index)
        self._slots[index] = value

    def _check(self, index: int) -> None:
        if not 0 <= index < len(self._slots):
            raise IndexError(f"there is no slot {index}: the array has {len(self._slots)} slots")
