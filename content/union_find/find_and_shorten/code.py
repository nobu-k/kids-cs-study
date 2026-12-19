def find_and_shorten(parents: list[int], element: int) -> int:
    """Returns the root, and lets all elements on the way there point to it."""
    #: begin
    root = find(parents, element)
    while parents[element] != root:
        parent = parents[element]
        parents[element] = root
        element = parent
    return root
    #: end
