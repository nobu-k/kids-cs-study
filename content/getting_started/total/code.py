def total(numbers: list[int]) -> int:
    """Returns the sum of the numbers."""
    #: begin
    result = 0
    for number in numbers:
        result += number
    return result
    #: end
