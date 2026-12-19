def append(count: int) -> float:
    """Appends `count` elements to your vector."""
    vector = Vector()

    def action() -> None:
        for i in range(count):
            vector.push(i)

    return time_of(action)


def append_slowly(count: int) -> float:
    """Grows by a single slot each time, instead of doubling the size."""

    def action() -> None:
        buffer = []
        for i in range(count):
            larger: list[int | None] = [None] * (i + 1)
            for j in range(i):
                larger[j] = buffer[j]
            larger[i] = i
            buffer = larger

    return time_of(action)


def measure_all() -> None:
    cases = {"double the size": append, "one more slot each time": append_slowly}
    measure("Adding n elements one by one", "n", [250, 500, 1000, 1500, 2000, 3000], cases)
