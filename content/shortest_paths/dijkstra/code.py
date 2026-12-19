def dijkstra(self, start: int) -> list[int | None]:
    """Returns a list with the length of the shortest way from `start` to each node.

    It is None for nodes that cannot be reached. No weight may be negative.
    """
    distances: list[int | None] = [None] * len(self)
    distances[start] = 0
    heap = MinHeap()
    heap.push((0, start))
    #: begin
    while len(heap) > 0:
        distance, node = heap.pop()
        if distance > distances[node]:
            continue
        for edge in self._edges[node]:
            if self._relax(distances, node, edge):
                heap.push((distances[edge.target], edge.target))
    return distances
    #: end
