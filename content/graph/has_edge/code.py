def has_edge(self, source, target):
    """Returns True if an edge leads from `source` to `target`."""
    #: begin
    return target in self._neighbors[source]
    #: end
