def has_edge(self, source: int, target: int) -> bool:
    """Returns True if an edge leads from `source` to `target`."""
    #: begin
    return target in self._neighbors[source]
    #: end
