import random
import time

COUNT = 2000

DATA = {
    "mixed": [random.randrange(COUNT) for _ in range(COUNT)],
    "sorted": list(range(COUNT)),
    "few different": [random.randrange(4) for _ in range(COUNT)],
}

METHODS = {
    "insertion sort": insertion_sort,
    "merge sort": merge_sort,
    "quicksort": quicksort,
    "counting sort": lambda numbers: counting_sort(numbers, COUNT),
}


def milliseconds(method, numbers):
    """Returns how long `method` takes for a copy of `numbers`."""
    copy = list(numbers)
    start = time.perf_counter()
    method(copy)
    return 1000 * (time.perf_counter() - start)


print(" " * 16, *[f"{name:>14}" for name in DATA])
for name, method in METHODS.items():
    times = [milliseconds(method, numbers) for numbers in DATA.values()]
    print(f"{name:<16}", *[f"{time:>14.2f}" for time in times])
