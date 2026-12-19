def improve(
    points: list[tuple[float, float]], a: float, b: float, rate: float
) -> tuple[float, float]:
    """Returns a and b after a small step downhill."""
    slope_a = slope_b = 0
    #: begin
    for x, y in points:
        error = a * x + b - y
        slope_a += 2 * error * x / len(points)
        slope_b += 2 * error / len(points)
    return a - rate * slope_a, b - rate * slope_b
    #: end
