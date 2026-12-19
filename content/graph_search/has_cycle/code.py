def has_cycle(self) -> bool:
    """Returns True if there is a way that leads back to where it began."""
    states = ["new"] * len(self)
    for node in range(len(self)):
        if states[node] == "new" and self._finds_cycle(node, states):
            return True
    return False

def _finds_cycle(self, node: int, states: list[str]) -> bool:
    """Visits `node`, which is new. Returns True if there is a cycle behind it.

    The states are "new", "active" and "done".
    """
    #: begin
    states[node] = "active"
    for neighbor in self._neighbors[node]:
        if states[neighbor] == "active":
            return True
        if states[neighbor] == "new" and self._finds_cycle(neighbor, states):
            return True
    states[node] = "done"
    return False
    #: end
