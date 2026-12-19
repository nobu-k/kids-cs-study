def append(count):
    """Appends `count` elements to your vector."""
    vector = Vector()

    def action():
        for i in range(count):
            vector.push(i)

    return time_of(action)


def append_slowly(count):
    """Grows by a single slot each time, instead of doubling the size."""

    def action():
        buffer = []
        for i in range(count):
            larger = [None] * (i + 1)
            for j in range(i):
                larger[j] = buffer[j]
            larger[i] = i
            buffer = larger

    return time_of(action)


def measure_all():
    cases = {"double the size": append, "one more slot each time": append_slowly}
    measure("Adding n elements one by one", "n", [250, 500, 1000, 1500, 2000, 3000], cases)
