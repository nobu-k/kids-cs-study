def with_insertion_sort(count):
    numbers = random_numbers(count)
    return time_of(lambda: insertion_sort(numbers))


def with_merge_sort(count):
    numbers = random_numbers(count)
    return time_of(lambda: merge_sort(numbers))


def measure_all():
    cases = {"merge sort": with_merge_sort, "insertion sort": with_insertion_sort}
    measure("Sorting n numbers in a mixed order", "n", [100, 250, 500, 1000, 1500, 2000], cases)
