def with_largest(count):
    numbers = list(range(count))
    return time_of(lambda: largest(numbers))


def with_has_duplicates(count):
    # All numbers are different, so that every pair has to be compared.
    numbers = list(range(count))
    return time_of(lambda: has_duplicates(numbers))


def measure_all():
    cases = {"has_duplicates": with_has_duplicates, "largest": with_largest}
    measure("O(n²) and O(n)", "n", [250, 500, 750, 1000, 1250], cases)
