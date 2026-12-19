def _fill_groups(self, start: int, groups: list[int | None]) -> bool:
    """Puts `start` into group 0, and all nodes that it can reach into the right group.

    Returns False if two neighbors end up in the same group, and True otherwise.
    """
    groups[start] = 0
    queue = deque([start])
    #: begin
    while queue:
        node = queue.popleft()
        for neighbor in self._neighbors[node]:
            if groups[neighbor] is None:
                groups[neighbor] = 1 - groups[node]
                queue.append(neighbor)
            elif groups[neighbor] == groups[node]:
                return False
    return True
    #: end
