def hit_ball(direction, center, radius):
    """Returns how far a ray goes until it hits the ball, or None."""
    (dx, dy, dz), (x, y, z) = direction, center
    #: begin
    b = dx * x + dy * y + dz * z
    c = x * x + y * y + z * z - radius * radius
    if b * b - c < 0:
        return None
    return b - math.sqrt(b * b - c)
    #: end
