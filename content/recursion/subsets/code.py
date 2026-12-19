def subsets(items: list[int]) -> list[list[int]]:
    """Returns a list of all ways to choose some of the items."""
    #: begin
    if not items:
        return [[]]
    without = subsets(items[1:])
    return without + [[items[0]] + chosen for chosen in without]
    #: end
