def brightness(normal, light):
    """Returns how bright a surface is, from 0 to 1."""
    #: begin
    return max(sum(a * b for a, b in zip(normal, light)), 0)
    #: end
