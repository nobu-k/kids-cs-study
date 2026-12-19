def prefix_sums(numbers: list[int]) -> list[int]:
    """Returns the sums of the first 0, 1, 2, ... numbers, up to the sum of all."""
    #: begin
    result = [0]
    for number in numbers:
        result.append(result[-1] + number)
    return result
    #: end
