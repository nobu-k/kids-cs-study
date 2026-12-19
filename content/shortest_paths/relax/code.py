def _relax(self, distances: list[int | None], source: int, edge: Edge) -> bool:
    """Improves the distance of `edge.target` if the way through `source` is shorter.

    A distance is None if no way is known. Returns True if there was an
    improvement.
    """
    #: begin
    if distances[source] is None:
        return False
    distance = distances[source] + edge.weight
    best = distances[edge.target]
    if best is not None and best <= distance:
        return False
    distances[edge.target] = distance
    return True
    #: end
