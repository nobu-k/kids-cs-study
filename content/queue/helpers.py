# Functions used by the tests.
def queue_with(slots, front, length):
    """Creates a queue with the given slots."""
    queue = Queue()
    queue._buffer = RawArray(len(slots))
    for i, value in enumerate(slots):
        queue._buffer[i] = value
    queue._front = front
    queue._length = length
    return queue


def slots(queue):
    """Returns the contents of all slots as a list."""
    return [queue._buffer[i] for i in range(len(queue._buffer))]
