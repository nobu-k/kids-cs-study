def nearest(examples: list[Example], x: float, y: float) -> str:
    """Returns the label of the example that is closest to (x, y)."""
    #: begin
    closest = min(examples, key=lambda other: (other.x - x) ** 2 + (other.y - y) ** 2)
    return closest.label
    #: end
