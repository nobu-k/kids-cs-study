def with_merge_sort(count: int) -> float:
    numbers = random_numbers(count)
    return time_of(lambda: merge_sort(numbers))


def with_quicksort(count: int) -> float:
    numbers = random_numbers(count)
    return time_of(lambda: quicksort(numbers))


def measure_all() -> None:
    cases = {"quicksort": with_quicksort, "merge sort": with_merge_sort}
    measure("Sorting n numbers in a mixed order", "n", [1000, 2500, 5000, 10000, 15000, 20000], cases)
