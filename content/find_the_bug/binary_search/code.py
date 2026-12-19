def binary_search(numbers: list[int], wanted: int) -> int | None:
    """Returns the index of `wanted` in the sorted list, or None if it is not there."""
    #: bug
    start = 0
    end = len(numbers)
    while end - start > 1:
        middle = (start + end) // 2
        if numbers[middle] == wanted:
            return middle
        if numbers[middle] < wanted:
            start = middle + 1
        else:
            end = middle
    return None
    #: begin
    start = 0
    end = len(numbers)
    while end - start > 0:
        middle = (start + end) // 2
        if numbers[middle] == wanted:
            return middle
        if numbers[middle] < wanted:
            start = middle + 1
        else:
            end = middle
    return None
    #: end
