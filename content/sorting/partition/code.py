def partition(numbers: list[int], low: int, high: int) -> tuple[int, int]:
    """Groups the positions from `low` up to, but not including, `high`.

    Returns where the group of numbers that are equal to the pivot begins and ends.
    """
    pivot = numbers[(low + high) // 2]
    start, i, end = low, low, high
    #: begin
    while i < end:
        if numbers[i] < pivot:
            numbers[i], numbers[start] = numbers[start], numbers[i]
            start += 1
            i += 1
        elif numbers[i] > pivot:
            end -= 1
            numbers[i], numbers[end] = numbers[end], numbers[i]
        else:
            i += 1
    return start, end
    #: end
