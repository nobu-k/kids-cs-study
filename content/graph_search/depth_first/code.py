def depth_first(self, start: int) -> list[int]:
    """Returns all nodes that can be reached from `start`, in the order of the visits."""
    visited = [False] * len(self)
    order = []
    self._visit(start, visited, order)
    return order

def _visit(self, node: int, visited: list[bool], order: list[int]) -> None:
    """Visits `node` and all nodes that can be reached from it, except visited ones.

    Appends each of them to `order`.
    """
    #: begin
    visited[node] = True
    order.append(node)
    for neighbor in self._neighbors[node]:
        if not visited[neighbor]:
            self._visit(neighbor, visited, order)
    #: end
