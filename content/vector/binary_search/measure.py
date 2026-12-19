def prepare(count: int) -> tuple[Vector, list[int]]:
    """Returns a sorted vector with the even numbers up to 2 * count, and 100 numbers to look for."""
    vector = Vector()
    for i in range(count):
        vector.push(2 * i)
    return vector, [number % (2 * count) for number in random_numbers(100)]


def with_binary_search(count: int) -> float:
    vector, wanted = prepare(count)
    return time_of(lambda: [vector.binary_search(value) for value in wanted])


def with_index_of(count: int) -> float:
    vector, wanted = prepare(count)
    return time_of(lambda: [vector.index_of(value) for value in wanted])


def measure_all() -> None:
    cases = {"binary_search": with_binary_search, "index_of": with_index_of}
    measure("Looking for 100 values among n elements", "n", [50, 100, 200, 400, 800], cases)
