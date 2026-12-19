def quicksort(numbers: list[int]) -> None:
    """Sorts the list `numbers` itself."""
    sort_range(numbers, 0, len(numbers))


def sort_range(numbers: list[int], low: int, high: int) -> None:
    """Sorts the positions from `low` up to, but not including, `high`."""
    #: begin
    if high - low < 2:
        return
    start, end = partition(numbers, low, high)
    sort_range(numbers, low, start)
    sort_range(numbers, end, high)
    #: end
