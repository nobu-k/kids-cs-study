def extend(self, values: list[int]) -> None:
    """Adds all `values` after the last element, in order."""
    #: begin
    for value in values:
        self.push(value)
    #: end
