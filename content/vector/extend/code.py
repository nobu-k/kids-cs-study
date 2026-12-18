def extend(self, values):
    """Adds all `values` after the last element, in order."""
    #: begin
    for value in values:
        self.push(value)
    #: end
