# Functions used by the tests.
def heap_with(items: list[int]) -> MinHeap:
    """Creates a heap with the given items, without checking their order."""
    heap = MinHeap()
    heap._items = list(items)
    return heap


def check_order(heap: MinHeap) -> None:
    """Checks that no element is smaller than its parent."""
    items = heap._items
    for i in range(1, len(items)):
        parent = (i - 1) // 2
        if items[i] < items[parent]:
            raise CheckFailed(
                f"{items[i]} at position {i} is smaller than"
                f" its parent {items[parent]} at position {parent}"
            )
