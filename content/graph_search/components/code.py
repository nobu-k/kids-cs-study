def components(self) -> list[int]:
    """Returns a list with the number of the connected component of each node.

    Every edge must lead in both directions.
    """
    result: list[int | None] = [None] * len(self)
    visited = [False] * len(self)
    #: begin
    count = 0
    for start in range(len(self)):
        if not visited[start]:
            nodes = []
            self._visit(start, visited, nodes)
            for node in nodes:
                result[node] = count
            count += 1
    return result
    #: end
