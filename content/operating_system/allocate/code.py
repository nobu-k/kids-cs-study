def allocate(holes: list[tuple[int, int]], size: int) -> int | None:
    """Takes `size` addresses from the first hole that is large enough. Returns the first one."""
    #: begin
    for i, (start, length) in enumerate(holes):
        if length >= size:
            holes[i] = (start + size, length - size)
            if length == size:
                del holes[i]
            return start
    return None
    #: end
