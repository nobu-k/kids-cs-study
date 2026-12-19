def walk(directory: dict[int, dict[int, int]], address: int) -> int | None:
    """Returns the real address, or None if the page does not exist."""
    #: begin
    page, offset = divmod(address, 4096)
    first, second = divmod(page, 1024)
    frame = directory.get(first, {}).get(second)
    if frame is None:
        return None
    return frame * 4096 + offset
    #: end
