def project(x: float, y: float, z: float, zoom: float) -> tuple[float, float]:
    """Returns the position of a point in space on the screen."""
    #: begin
    return zoom * x / z, zoom * y / z
    #: end
