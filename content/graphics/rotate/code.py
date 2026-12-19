def rotate(x: float, y: float, angle: float) -> tuple[float, float]:
    """Returns the point after a turn around (0, 0)."""
    #: begin
    sine, cosine = math.sin(angle), math.cos(angle)
    return x * cosine - y * sine, x * sine + y * cosine
    #: end
