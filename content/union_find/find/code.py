def find(parents: list[int], element: int) -> int:
    """Returns the root of the group to which `element` belongs."""
    #: begin
    while parents[element] != element:
        element = parents[element]
    return element
    #: end
