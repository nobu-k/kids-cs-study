def has_negative_cycle(self, start: int) -> bool:
    """Returns True if a cycle with a negative length can be reached from `start`."""
    #: begin
    distances = self.bellman_ford(start)
    for source in range(len(self)):
        for edge in self._edges[source]:
            if self._relax(distances, source, edge):
                return True
    return False
    #: end
