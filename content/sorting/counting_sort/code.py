def counting_sort(numbers: list[int], limit: int) -> list[int]:
    """Returns a sorted list with the same numbers, which are all in range(limit)."""
    #: begin
    counts = [0] * limit
    for number in numbers:
        counts[number] += 1
    result = []
    for number in range(limit):
        result.extend([number] * counts[number])
    return result
    #: end
