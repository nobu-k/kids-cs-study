def bellman_ford(self, start: int) -> list[int | None]:
    """Returns a list with the length of the shortest way from `start` to each node.

    It is None for nodes that cannot be reached. Weights may be negative, but
    there must not be a cycle with a negative length.
    """
    #: begin
    distances: list[int | None] = [None] * len(self)
    distances[start] = 0
    for _ in range(len(self) - 1):
        for source in range(len(self)):
            for edge in self._edges[source]:
                self._relax(distances, source, edge)
    return distances
    #: end
