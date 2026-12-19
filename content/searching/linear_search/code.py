def linear_search(numbers: list[int], wanted: int) -> int | None:
    """Returns the first position of `wanted` in the list, or None if it is not there."""
    #: begin
    for i in range(len(numbers)):
        if numbers[i] == wanted:
            return i
    return None
    #: end
