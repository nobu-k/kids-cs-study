def to_matrix(self) -> list[list[bool]]:
    """Returns a table in which `table[a][b]` says whether an edge leads from a to b."""
    #: begin
    table = [[False] * len(self) for _ in range(len(self))]
    for source in range(len(self)):
        for target in self._neighbors[source]:
            table[source][target] = True
    return table
    #: end
