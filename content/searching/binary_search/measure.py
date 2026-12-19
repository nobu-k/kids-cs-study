def prepare(count: int) -> tuple[list[int], list[int]]:
    """Returns a sorted list with the even numbers up to 2 * count, and 100 numbers to look for."""
    numbers = list(range(0, 2 * count, 2))
    return numbers, [number % (2 * count) for number in random_numbers(100)]


def with_binary_search(count: int) -> float:
    numbers, wanted = prepare(count)
    return time_of(lambda: [binary_search(numbers, number) for number in wanted])


def with_linear_search(count: int) -> float:
    numbers, wanted = prepare(count)
    return time_of(lambda: [linear_search(numbers, number) for number in wanted])


def measure_all() -> None:
    cases = {"binary_search": with_binary_search, "linear_search": with_linear_search}
    measure("Looking for 100 of n numbers", "n", [100, 200, 400, 800, 1600], cases)
