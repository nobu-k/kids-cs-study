def escape_time(x: float, y: float, limit: int) -> int:
    """Returns the round in which the point (x, y) escapes, or the limit."""
    #: begin
    a = b = 0
    for i in range(1, limit + 1):
        a, b = a * a - b * b + x, 2 * a * b + y
        if a * a + b * b > 4:
            return i
    return limit
    #: end
