def path_length(self, path: list[int]) -> int | None:
    """Returns the sum of the weights along `path`, a list of nodes.

    Returns None if one of the edges does not exist.
    """
    #: begin
    length = 0
    for i in range(1, len(path)):
        weight = self._weight(path[i - 1], path[i])
        if weight is None:
            return None
        length += weight
    return length
    #: end

def _weight(self, source: int, target: int) -> int | None:
    """Returns the weight of the edge from `source` to `target`, or None."""
    for edge in self._edges[source]:
        if edge.target == target:
            return edge.weight
    return None
