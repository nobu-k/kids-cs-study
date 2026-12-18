def add_edge(self, source, target):
    """Adds an edge that leads from `source` to `target`."""
    #: begin
    self._neighbors[source].append(target)
    #: end
