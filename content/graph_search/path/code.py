def path(self, start: int, goal: int) -> list[int] | None:
    """Returns the nodes on a shortest way from `start` to `goal`.

    Returns None if there is no way.
    """
    previous = self._previous_nodes(start)
    #: begin
    if goal != start and previous[goal] is None:
        return None
    result = [goal]
    while result[-1] != start:
        result.append(previous[result[-1]])
    result.reverse()
    return result
    #: end

def _previous_nodes(self, start: int) -> list[int | None]:
    """Returns for each node the one before it on a shortest way from `start`.

    It is None for `start` and for nodes that cannot be reached.
    """
    previous: list[int | None] = [None] * len(self)
    queue = deque([start])
    while queue:
        node = queue.popleft()
        for neighbor in self._neighbors[node]:
            if neighbor != start and previous[neighbor] is None:
                previous[neighbor] = node
                queue.append(neighbor)
    return previous
