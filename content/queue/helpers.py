# Functions used by the tests.
def queue_with(slots: list[int | None], front: int, length: int) -> Queue:
    """Creates a queue with the given slots."""
    queue = Queue()
    queue._buffer = RawArray(len(slots))
    for i, value in enumerate(slots):
        queue._buffer[i] = value
    queue._front = front
    queue._length = length
    return queue


def slots(queue: Queue) -> list[int | None]:
    """Returns the contents of all slots as a list."""
    return [queue._buffer[i] for i in range(len(queue._buffer))]
