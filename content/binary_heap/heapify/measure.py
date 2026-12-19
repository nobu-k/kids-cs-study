def descending(count: int) -> list[int]:
    """With this order, each new element has to rise to the top."""
    return list(range(count, 0, -1))


def with_heapify(count: int) -> float:
    numbers = descending(count)
    return time_of(lambda: MinHeap.from_list(numbers))


def with_push(count: int) -> float:
    numbers = descending(count)

    def action() -> None:
        heap = MinHeap()
        for number in numbers:
            heap.push(number)

    return time_of(action)


def measure_all() -> None:
    cases = {"heapify": with_heapify, "push, one by one": with_push}
    measure("Creating a heap with n elements", "n", [500, 1000, 2000, 4000, 6000, 8000], cases)
