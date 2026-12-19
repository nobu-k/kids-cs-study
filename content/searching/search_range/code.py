def search(numbers: list[int], wanted: int) -> int | None:
    """Returns a position of `wanted` in the sorted list, or None if it is not there."""
    return search_range(numbers, wanted, 0, len(numbers))


def search_range(numbers: list[int], wanted: int, low: int, high: int) -> int | None:
    """Searches the positions from `low` up to, but not including, `high`."""
    #: begin
    if low == high:
        return None
    middle = (low + high) // 2
    if numbers[middle] == wanted:
        return middle
    if numbers[middle] < wanted:
        return search_range(numbers, wanted, middle + 1, high)
    return search_range(numbers, wanted, low, middle)
    #: end
