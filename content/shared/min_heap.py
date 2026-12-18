#: provided MinHeap: push(item), pop(), len(heap), as in the topic Binary heap
import heapq


class MinHeap:
    """Hands out the smallest item first."""

    def __init__(self):
        self._items = []

    def __len__(self):
        return len(self._items)

    def push(self, item):
        """Adds `item`."""
        heapq.heappush(self._items, item)

    def pop(self):
        """Removes the smallest item and returns it."""
        return heapq.heappop(self._items)
