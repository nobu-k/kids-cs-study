def in_degrees(self) -> list[int]:
    """Returns a list with the number of edges that lead to each node."""
    #: begin
    result = [0] * len(self)
    for targets in self._neighbors:
        for target in targets:
            result[target] += 1
    return result
    #: end
