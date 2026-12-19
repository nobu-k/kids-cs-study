def binary_search(numbers: list[int], wanted: int) -> int | None:
    """Returns a position of `wanted` in the sorted list, or None if it is not there."""
    #: begin
    low = 0
    high = len(numbers)
    while low < high:
        middle = (low + high) // 2
        if numbers[middle] == wanted:
            return middle
        if numbers[middle] < wanted:
            low = middle + 1
        else:
            high = middle
    return None
    #: end
