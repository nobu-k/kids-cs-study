#: baseline Stack: push(value), pop(), peek(), len(s)
class Stack:
    """A stack: the element that was added last is the first to leave."""

    def __init__(self):
        """Creates an empty stack."""
        self._items = []

    def __len__(self):
        """`len(s)`: returns the number of elements."""
        return len(self._items)

    def push(self, value):
        """Puts `value` on top."""
        self._items.append(value)

    def pop(self):
        """Removes the element on top and returns it. Raises IndexError if there is none."""
        return self._items.pop()

    def peek(self):
        """Returns the element on top. Raises IndexError if there is none."""
        return self._items[-1]


#: sections
