def shortest_path(self, start: int, goal: int) -> list[int] | None:
    """Returns the nodes on the shortest way from `start` to `goal`.

    Returns None if there is no way. No weight may be negative.
    """
    previous = self._previous_nodes(start)
    if goal != start and previous[goal] is None:
        return None
    path = [goal]
    while path[-1] != start:
        path.append(previous[path[-1]])
    path.reverse()
    return path

def _previous_nodes(self, start: int) -> list[int | None]:
    """Returns for each node the one before it on the shortest way from `start`.

    It is None for `start` and for nodes that cannot be reached.
    """
    #: bug
    # TODO: this is Dijkstra's algorithm. Fill in `previous`, too.
    previous: list[int | None] = [None] * len(self)
    distances: list[int | None] = [None] * len(self)
    distances[start] = 0
    heap = MinHeap()
    heap.push((0, start))
    while len(heap) > 0:
        distance, node = heap.pop()
        if distance > distances[node]:
            continue
        for edge in self._edges[node]:
            if self._relax(distances, node, edge):
                heap.push((distances[edge.target], edge.target))
    return previous
    #: begin
    previous: list[int | None] = [None] * len(self)
    distances: list[int | None] = [None] * len(self)
    distances[start] = 0
    heap = MinHeap()
    heap.push((0, start))
    while len(heap) > 0:
        distance, node = heap.pop()
        if distance > distances[node]:
            continue
        for edge in self._edges[node]:
            if self._relax(distances, node, edge):
                previous[edge.target] = node
                heap.push((distances[edge.target], edge.target))
    return previous
    #: end
