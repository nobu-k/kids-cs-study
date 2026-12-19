def largest_sum(numbers: list[int]) -> int:
    """Returns the largest sum of a contiguous part with at least one number."""
    #: begin
    current = largest = numbers[0]
    for number in numbers[1:]:
        current = max(number, current + number)
        largest = max(largest, current)
    return largest
    #: end
