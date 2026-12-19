def a_star(
    self, start: int, goal: int, estimates: list[int]
) -> tuple[int | None, list[int]]:
    """Returns the length of the shortest way from `start` to `goal`, or None, and a
    list of the visited nodes.

    `estimates` has for each node a number that is not greater than its distance
    from the goal. No weight may be negative.
    """
    #: bug
    # TODO: this is `distance_to`. Use the estimates in the heap.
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
        if node == goal:
            return distances[goal], visited
        for edge in self._edges[node]:
            if self._relax(distances, node, edge):
                heap.push((distances[edge.target], edge.target))
    return None, visited
    #: begin
    distances: list[int | None] = [None] * len(self)
    distances[start] = 0
    visited = []
    is_visited = [False] * len(self)
    heap = MinHeap()
    heap.push((estimates[start], start))
    while len(heap) > 0:
        _, node = heap.pop()
        if is_visited[node]:
            continue
        is_visited[node] = True
        visited.append(node)
        if node == goal:
            return distances[goal], visited
        for edge in self._edges[node]:
            if self._relax(distances, node, edge):
                heap.push((distances[edge.target] + estimates[edge.target], edge.target))
    return None, visited
    #: end
