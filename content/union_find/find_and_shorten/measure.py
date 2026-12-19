def chain(count: int) -> list[int]:
    return [0] + list(range(count - 1))


def with_find(count: int) -> float:
    parents = chain(count)
    return time_of(lambda: [find(parents, element) for element in reversed(range(count))])


def with_find_and_shorten(count: int) -> float:
    parents = chain(count)
    return time_of(lambda: [find_and_shorten(parents, element) for element in reversed(range(count))])


def measure_all() -> None:
    cases = {"find_and_shorten": with_find_and_shorten, "find": with_find}
    measure("Finding the root for all n elements of a chain", "n", [250, 500, 1000, 1500, 2000], cases)
