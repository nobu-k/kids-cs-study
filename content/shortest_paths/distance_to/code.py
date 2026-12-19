def distance_to(self, start: int, goal: int) -> tuple[int | None, list[int]]:
    """Returns the length of the shortest way from `start` to `goal`, or None, and a
    list of the visited nodes. No weight may be negative.
    """
    distances: list[int | None] = [None] * len(self)
    distances[start] = 0
    visited = []
    is_visited = [False] * len(self)
    heap = MinHeap()
    heap.push((0, start))
    while len(heap) > 0:
        _, node = heap.pop()
        if is_visited[node]:
            continue
        is_visited[node] = True
        visited.append(node)
        #: bug
        # TODO: stop if this is the goal
        #: begin
        if node == goal:
            return distances[goal], visited
        #: end
        for edge in self._edges[node]:
            if self._relax(distances, node, edge):
                heap.push((distances[edge.target], edge.target))
    return None, visited
