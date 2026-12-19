def learn_routes(known: dict[str, int], heard: dict[str, int], cost: int) -> bool:
    """Improves `known` with the distances of a neighbor. Returns whether it has changed."""
    #: begin
    changed = False
    for place, distance in heard.items():
        if place not in known or cost + distance < known[place]:
            known[place] = cost + distance
            changed = True
    return changed
    #: end
