def has_duplicates(numbers: list[int]) -> bool:
    """Returns whether a number occurs more than once."""
    #: begin
    for i in range(len(numbers)):
        for j in range(i + 1, len(numbers)):
            if numbers[i] == numbers[j]:
                return True
    return False
    #: end
