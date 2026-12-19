#: baseline Stack: push(value), pop(), peek(), len(s)
from typing import Any


class Stack:
    """A stack: the element that was added last is the first to leave."""

    def __init__(self) -> None:
        """Creates an empty stack."""
        self._items: list[Any] = []

    def __len__(self) -> int:
        """`len(s)`: returns the number of elements."""
        return len(self._items)

    def push(self, value: Any) -> None:
        """Puts `value` on top."""
        self._items.append(value)

    def pop(self) -> Any:
        """Removes the element on top and returns it. Raises IndexError if there is none."""
        return self._items.pop()

    def peek(self) -> Any:
        """Returns the element on top. Raises IndexError if there is none."""
        return self._items[-1]


#: sections
