def add_edge(self, source: int, target: int) -> None:
    """Adds an edge that leads from `source` to `target`."""
    #: begin
    self._neighbors[source].append(target)
    #: end
