#: provided MinHeap: push(item), pop(), len(heap), as in the topic Binary heap
import heapq
from typing import Any


class MinHeap:
    """Hands out the smallest item first."""

    def __init__(self) -> None:
        self._items: list[Any] = []

    def __len__(self) -> int:
        return len(self._items)

    def push(self, item: Any) -> None:
        """Adds `item`."""
        heapq.heappush(self._items, item)

    def pop(self) -> Any:
        """Removes the smallest item and returns it."""
        return heapq.heappop(self._items)
