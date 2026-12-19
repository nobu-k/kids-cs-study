def largest_tile(width: int, height: int) -> int:
    """Returns the side of the largest square tile that covers a floor without cutting."""
    #: bug
    side = min(width, height)
    while width % side != 0 or height % side != 0:
        side -= 1
    return side
    #: begin
    while height != 0:
        width, height = height, width % height
    return width
    #: end
