def pieces(position: int, length: int, size: int) -> list[tuple[int, int, int]]:
    """Returns the parts of the blocks that contain these bytes of a file."""
    parts = []
    while length > 0:
        #: bug
        length = 0
        #: begin
        start = position % size
        part = min(size - start, length)
        parts.append((position // size, start, part))
        position += part
        length -= part
        #: end
    return parts
