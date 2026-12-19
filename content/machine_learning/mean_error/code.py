def mean_error(points: list[tuple[float, float]], a: float, b: float) -> float:
    """Returns the average of the squared errors of the line a * x + b."""
    #: begin
    return sum((a * x + b - y) ** 2 for x, y in points) / len(points)
    #: end
