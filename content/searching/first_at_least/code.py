def first_at_least(numbers: list[int], wanted: int) -> int:
    """Returns the first position whose number is not smaller than `wanted`.

    The list is sorted. If all numbers are smaller, the result is its length.
    """
    #: begin
    low = 0
    high = len(numbers)
    while low < high:
        middle = (low + high) // 2
        if numbers[middle] < wanted:
            low = middle + 1
        else:
            high = middle
    return low
    #: end
