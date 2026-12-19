def sort_by_digit(numbers: list[int], power: int) -> list[int]:
    """Returns the numbers in the order of one digit.

    `power` is 1 for the ones, 10 for the tens, and so on. Numbers with the same
    digit stay in the same order.
    """
    #: begin
    buckets = [[] for _ in range(10)]
    for number in numbers:
        buckets[number // power % 10].append(number)
    return [number for bucket in buckets for number in bucket]
    #: end


def radix_sort(numbers: list[int]) -> list[int]:
    """Returns a sorted list with the same numbers. None of them is negative."""
    largest = max(numbers, default=0)
    result = list(numbers)
    power = 1
    while largest // power > 0:
        result = sort_by_digit(result, power)
        power *= 10
    return result
