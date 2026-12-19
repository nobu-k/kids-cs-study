def happened_before(first: list[int], second: list[int]) -> bool:
    """Returns whether the second event knows everything about the first one, and more."""
    #: begin
    return first != second and all(a <= b for a, b in zip(first, second))
    #: end
