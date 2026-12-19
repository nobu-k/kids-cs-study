def reversed(self) -> Graph:
    """Returns a new graph in which all edges lead in the opposite direction."""
    #: begin
    result = Graph(len(self))
    for source in range(len(self)):
        for target in self._neighbors[source]:
            result.add_edge(target, source)
    return result
    #: end
