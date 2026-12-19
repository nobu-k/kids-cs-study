def move_centers(points: list[Point], centers: list[Point]) -> list[Point]:
    """Returns the centers after each has moved to the middle of its points."""
    result = []
    for i, center in enumerate(centers):
        #: begin
        own = [point for point in points if nearest_center(centers, point) == i]
        if own:
            x = sum(x for x, _ in own) / len(own)
            y = sum(y for _, y in own) / len(own)
            center = (x, y)
        result.append(center)
        #: end
    return result
