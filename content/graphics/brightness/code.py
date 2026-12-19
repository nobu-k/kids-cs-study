def brightness(normal: Vector, light: Vector) -> float:
    """Returns how bright a surface is, from 0 to 1."""
    #: begin
    return max(sum(a * b for a, b in zip(normal, light)), 0)
    #: end
