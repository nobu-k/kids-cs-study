def choose_block(erased: list[int], used: list[bool]) -> int | None:
    """Returns the free block that has been erased least often, or None."""
    #: begin
    free = [block for block in range(len(erased)) if not used[block]]
    return min(free, key=lambda block: erased[block], default=None)
    #: end
