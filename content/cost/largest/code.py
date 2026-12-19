def largest(numbers: list[int]) -> int:
    """Returns the largest of the numbers. There is at least one."""
    #: begin
    result = numbers[0]
    for number in numbers:
        if number > result:
            result = number
    return result
    #: end
