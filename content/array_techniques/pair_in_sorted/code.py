def pair_in_sorted(numbers: list[int], target: int) -> tuple[int, int] | None:
    """Returns the positions of two numbers with the sum `target`, or None.

    The numbers are in ascending order.
    """
    #: begin
    low = 0
    high = len(numbers) - 1
    while low < high:
        total = numbers[low] + numbers[high]
        if total == target:
            return low, high
        if total < target:
            low += 1
        else:
            high -= 1
    return None
    #: end
