def connect(self, a, b):
    """Adds edges between `a` and `b` in both directions."""
    #: begin
    self.add_edge(a, b)
    self.add_edge(b, a)
    #: end
