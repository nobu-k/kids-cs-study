#: provided Import: Callable, the type of functions
from collections.abc import Callable


#: baseline Entry: key, value, previous and next
class Entry:
    """A key and its value. Each entry knows its two neighbors in the list."""

    def __init__(self, key: str, value: int) -> None:
        self.key = key
        self.value = value
        self.previous: Entry | None = None
        self.next: Entry | None = None


#: show
class Cache:
    """Remembers a limited number of values. Forgets the least recently used one first."""

    #: baseline Fields _capacity, _entries and _ends, constructor, len(cache)
    def __init__(self, capacity: int) -> None:
        """Creates an empty cache with room for `capacity` entries (at least 1)."""
        self._capacity = capacity
        # A dictionary that finds the entry for a key.
        self._entries: dict[str, Entry] = {}
        # A special entry that is always there. It connects both ends of the list:
        # its next entry is the most recently used one, and its previous entry is the
        # least recently used one. In an empty list, it is its own neighbor.
        self._ends = Entry("", 0)
        self._ends.previous = self._ends
        self._ends.next = self._ends

    def __len__(self) -> int:
        """`len(cache)`: returns the number of entries."""
        return len(self._entries)

    #: sections
