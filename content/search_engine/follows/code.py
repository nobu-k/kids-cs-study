def follows(first: list[int], second: list[int]) -> list[int]:
    """Returns the places of the first word directly before the second one."""
    #: begin
    places = set(second)
    return [place for place in first if place + 1 in places]
    #: end
