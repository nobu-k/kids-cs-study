def take_blocks(used: list[bool], count: int) -> list[int] | None:
    """Returns the first free blocks, or None if there are not enough."""
    #: begin
    free = [block for block, is_used in enumerate(used) if not is_used]
    if len(free) < count:
        return None
    return free[:count]
    #: end
