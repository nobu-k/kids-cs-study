def project(x, y, z, zoom):
    """Returns the position of a point in space on the screen."""
    #: begin
    return zoom * x / z, zoom * y / z
    #: end
