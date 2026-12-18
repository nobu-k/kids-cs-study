def two_groups(self):
    """Divides the nodes into two groups, so that no neighbors are in the same one.

    Returns a list with the group of each node, 0 or 1, or None if it is
    impossible. Every edge must lead in both directions.
    """
    #: begin
    groups = [None] * len(self)
    for start in range(len(self)):
        if groups[start] is not None:
            continue
        groups[start] = 0
        queue = deque([start])
        while queue:
            node = queue.popleft()
            for neighbor in self._neighbors[node]:
                if groups[neighbor] is None:
                    groups[neighbor] = 1 - groups[node]
                    queue.append(neighbor)
                elif groups[neighbor] == groups[node]:
                    return None
    return groups
    #: end
