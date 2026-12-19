def between(node: Node, low: int, high: int) -> list[int]:
    """Returns all keys from `low` to `high`, in order."""
    first = bisect_left(node.keys, low)
    last = bisect_right(node.keys, high)
    if not node.children:
        return node.keys[first:last]
    #: begin
    found = between(node.children[first], low, high)
    for position in range(first, last):
        found.append(node.keys[position])
        found += between(node.children[position + 1], low, high)
    return found
    #: end
