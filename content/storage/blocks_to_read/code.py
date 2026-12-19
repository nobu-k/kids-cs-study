def blocks_to_read(blocks: list[tuple[int, int]], low: int, high: int) -> list[int]:
    """Returns the indexes of the blocks that may contain a value from low to high."""
    #: begin
    return [
        index
        for index, (smallest, largest) in enumerate(blocks)
        if smallest <= high and largest >= low
    ]
    #: end
