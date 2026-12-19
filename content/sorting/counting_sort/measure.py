def ages(count: int) -> list[int]:
    return [number % 100 for number in random_numbers(count)]


def with_counting_sort(count: int) -> float:
    numbers = ages(count)
    return time_of(lambda: counting_sort(numbers, 100))


def with_quicksort(count: int) -> float:
    numbers = ages(count)
    return time_of(lambda: quicksort(numbers))


def measure_all() -> None:
    cases = {"counting sort": with_counting_sort, "quicksort": with_quicksort}
    measure("Sorting n numbers below 100", "n", [1000, 5000, 10000, 20000, 30000], cases)
