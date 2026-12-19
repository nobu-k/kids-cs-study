def breadth_first(self, start: int) -> list[int]:
    """Returns all nodes that can be reached from `start`, the nearest ones first."""
    found = [False] * len(self)
    found[start] = True
    order = []
    queue = deque([start])
    #: begin
    while queue:
        node = queue.popleft()
        order.append(node)
        for neighbor in self._neighbors[node]:
            if not found[neighbor]:
                found[neighbor] = True
                queue.append(neighbor)
    return order
    #: end
