def breadth_first(self, start):
    """Returns all nodes that can be reached from `start`, the nearest ones first."""
    #: begin
    found = [False] * len(self)
    found[start] = True
    order = []
    queue = deque([start])
    while queue:
        node = queue.popleft()
        order.append(node)
        for neighbor in self._neighbors[node]:
            if not found[neighbor]:
                found[neighbor] = True
                queue.append(neighbor)
    return order
    #: end
