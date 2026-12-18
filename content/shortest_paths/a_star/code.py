def a_star(self, start, goal, estimates):
    """Returns the length of the shortest way from `start` to `goal`, or None, and a
    list of the visited nodes.

    `estimates` has for each node a number that is not greater than its distance
    from the goal. No weight may be negative.
    """
    #: begin
    distances = [None] * len(self)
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
                total = distances[edge.target] + estimates[edge.target]
                heap.push((total, edge.target))
    return None, visited
    #: end
