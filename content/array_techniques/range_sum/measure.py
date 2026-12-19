def questions(count: int) -> list[tuple[int, int]]:
    """100 ranges, each with half of the numbers."""
    return [(i * count // 200, i * count // 200 + count // 2) for i in range(100)]


def with_adding_up(count: int) -> float:
    numbers = random_numbers(count)
    return time_of(lambda: [sum(numbers[low:high]) for low, high in questions(count)])


def with_range_sum(count: int) -> float:
    prefix = prefix_sums(random_numbers(count))
    return time_of(lambda: [range_sum(prefix, low, high) for low, high in questions(count)])


def measure_all() -> None:
    cases = {"adding up": with_adding_up, "range_sum": with_range_sum}
    measure("100 sums of n / 2 numbers", "n", [2000, 4000, 6000, 8000, 10000], cases)
