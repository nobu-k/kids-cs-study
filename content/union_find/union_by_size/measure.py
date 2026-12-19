def find_all(parents: list[int]) -> None:
    for element in range(len(parents)):
        find(parents, element)


def with_union(count: int) -> float:
    parents = list(range(count))
    for element in range(1, count):
        union(parents, element, element - 1)
    return time_of(lambda: find_all(parents))


def with_union_by_size(count: int) -> float:
    parents, sizes = list(range(count)), [1] * count
    for element in range(1, count):
        union_by_size(parents, sizes, element, element - 1)
    return time_of(lambda: find_all(parents))


def measure_all() -> None:
    cases = {"union_by_size": with_union_by_size, "union": with_union}
    measure("Calling find for n elements after n unions", "n", [250, 500, 1000, 1500, 2000], cases)
