def topological_order(self) -> list[int] | None:
    """Returns all nodes in an order in which every edge leads forward.

    Returns None if there is no such order, because the graph has a cycle.
    """
    waiting_for = self._in_degrees()
    #: begin
    ready = deque(node for node in range(len(self)) if waiting_for[node] == 0)
    order = []
    while ready:
        node = ready.popleft()
        order.append(node)
        for neighbor in self._neighbors[node]:
            waiting_for[neighbor] -= 1
            if waiting_for[neighbor] == 0:
                ready.append(neighbor)
    return order if len(order) == len(self) else None
    #: end

def _in_degrees(self) -> list[int]:
    """Returns a list with the number of edges that lead to each node."""
    result = [0] * len(self)
    for targets in self._neighbors:
        for target in targets:
            result[target] += 1
    return result
