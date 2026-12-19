def sort_mixed(count: int) -> float:
    numbers = random_numbers(count)
    return time_of(lambda: insertion_sort(numbers))


def sort_sorted(count: int) -> float:
    numbers = list(range(count))
    return time_of(lambda: insertion_sort(numbers))


def measure_all() -> None:
    cases = {"mixed order": sort_mixed, "already sorted": sort_sorted}
    measure("insertion_sort with n numbers", "n", [200, 500, 1000, 1500, 2000], cases)
