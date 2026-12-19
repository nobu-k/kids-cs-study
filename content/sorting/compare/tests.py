METHODS = {
    "insertion sort": insertion_sort,
    "merge sort": merge_sort,
    "quicksort": quicksort,
    "counting sort": lambda numbers: counting_sort(numbers, COUNT),
}


def test_the_competition():
    data = {
        "mixed": many_numbers(COUNT, COUNT),
        "sorted": list(range(COUNT)),
        "few different": many_numbers(COUNT, 4),
    }
    print(" " * 22, *[f"{name:>14}" for name in data])
    for name, method in METHODS.items():
        times = [milliseconds(method, numbers) or 0 for numbers in data.values()]
        print(f"      {name:<16}", *[f"{time:>14.2f}" for time in times])


def wait(_: list[int]) -> None:
    """Does nothing for 20 milliseconds."""
    end = time.perf_counter() + 0.02
    while time.perf_counter() < end:
        pass


def test_a_method_that_takes_20_milliseconds():
    result = milliseconds(wait, [])
    print(f"      measured: {result:.2f} milliseconds")
    check_equal("Is the result at least 20?", result >= 20, True)
    check_equal("Is the result less than 1000?", result < 1000, True)


def test_the_method_gets_a_copy():
    numbers, received = [3, 1, 2], []

    def method(copy: list[int]) -> None:
        received.extend(copy)
        copy.sort()

    milliseconds(method, numbers)
    check_equal("the numbers that the method gets", received, [3, 1, 2])
    check_equal("the numbers after that", numbers, [3, 1, 2])
