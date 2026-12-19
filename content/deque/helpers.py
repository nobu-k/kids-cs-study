# Functions used by the tests.
def deque_with(slots: list[int | None], front: int, length: int) -> Deque:
    """Creates a deque with the given slots."""
    deque = Deque()
    deque._buffer = RawArray(len(slots))
    for i, value in enumerate(slots):
        deque._buffer[i] = value
    deque._front = front
    deque._length = length
    return deque


def deque_of(values: list[int]) -> Deque:
    """Creates a deque with the given elements."""
    deque = Deque()
    for value in values:
        deque.push_back(value)
    return deque


def slots(deque: Deque) -> list[int | None]:
    """Returns the contents of all slots as a list."""
    return [deque._buffer[i] for i in range(len(deque._buffer))]


def elements(deque: Deque) -> list[int]:
    """Returns the elements, from the first to the last one, as a list."""
    size = len(deque._buffer)
    return [deque._buffer[(deque._front + i) % size] for i in range(len(deque))]
