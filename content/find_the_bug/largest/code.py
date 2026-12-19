def largest(numbers: list[int]) -> int:
    """Returns the largest number. There is at least one."""
    #: bug
    result = 0
    for number in numbers:
        if number > result:
            result = number
    return result
    #: begin
    result = numbers[0]
    for number in numbers:
        if number > result:
            result = number
    return result
    #: end
