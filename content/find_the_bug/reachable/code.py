from collections import deque


def reachable(neighbors: list[list[int]], start: int) -> list[int]:
    """Returns the nodes that can be reached from `start`, the closest ones first."""
    #: bug
    result = []
    visited = set()
    queue = deque([start])
    while queue:
        node = queue.popleft()
        visited.add(node)
        result.append(node)
        for neighbor in neighbors[node]:
            if neighbor not in visited:
                queue.append(neighbor)
    return result
    #: begin
    result = []
    visited = {start}
    queue = deque([start])
    while queue:
        node = queue.popleft()
        result.append(node)
        for neighbor in neighbors[node]:
            if neighbor not in visited:
                visited.add(neighbor)
                queue.append(neighbor)
    return result
    #: end
