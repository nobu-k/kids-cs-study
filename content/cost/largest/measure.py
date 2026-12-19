def with_largest(count: int) -> float:
    numbers = random_numbers(count)
    return time_of(lambda: largest(numbers))


def measure_all() -> None:
    sizes = [40000, 80000, 120000, 160000, 200000]
    measure("Finding the largest of n numbers", "n", sizes, {"largest": with_largest})
