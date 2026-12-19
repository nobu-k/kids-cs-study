def learn_routes(known, heard, cost):
    """Improves `known` with the distances of a neighbor. Returns whether it has changed."""
    #: begin
    changed = False
    for place, distance in heard.items():
        if place not in known or cost + distance < known[place]:
            known[place] = cost + distance
            changed = True
    return changed
    #: end
