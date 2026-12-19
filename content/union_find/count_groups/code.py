def count_groups(parents: list[int]) -> int:
    """Returns the number of groups."""
    #: begin
    return sum(parents[element] == element for element in range(len(parents)))
    #: end
