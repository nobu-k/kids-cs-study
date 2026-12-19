def permutations(items: list[int]) -> list[list[int]]:
    """Returns a list of all orders of the items."""
    #: begin
    if not items:
        return [[]]
    result = []
    for i in range(len(items)):
        others = items[:i] + items[i + 1:]
        for order in permutations(others):
            result.append([items[i]] + order)
    return result
    #: end
