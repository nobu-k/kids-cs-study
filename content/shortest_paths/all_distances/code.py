def all_distances(self) -> list[list[int | None]]:
    """Returns a table: `table[a][b]` is the length of the shortest way from a to b.

    It is None if there is no way. Weights may be negative, but there must not be
    a cycle with a negative length.
    """
    table: list[list[int | None]] = [[None] * len(self) for _ in range(len(self))]
    for source in range(len(self)):
        for edge in self._edges[source]:
            table[source][edge.target] = edge.weight
        table[source][source] = 0
    self._allow_stopovers(table)
    return table

def _allow_stopovers(self, table: list[list[int | None]]) -> None:
    """Improves the entries of `table` with ways that lead through other nodes."""
    #: begin
    for stopover in range(len(self)):
        for a in range(len(self)):
            for b in range(len(self)):
                first, second = table[a][stopover], table[stopover][b]
                if first is None or second is None:
                    continue
                if table[a][b] is None or first + second < table[a][b]:
                    table[a][b] = first + second
    #: end
