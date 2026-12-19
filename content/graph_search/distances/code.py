def distances(self, start: int) -> list[int | None]:
    """Returns a list with the number of steps from `start` to each node.

    It is None for nodes that cannot be reached.
    """
    #: begin
    result: list[int | None] = [None] * len(self)
    result[start] = 0
    queue = deque([start])
    while queue:
        node = queue.popleft()
        for neighbor in self._neighbors[node]:
            if result[neighbor] is None:
                result[neighbor] = result[node] + 1
                queue.append(neighbor)
    return result
    #: end
