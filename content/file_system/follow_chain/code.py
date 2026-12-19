def follow_chain(following: list[int | None], first: int) -> list[int]:
    """Returns the blocks of a file. `following` has the next block of each block."""
    #: begin
    blocks = []
    block = first
    while block is not None:
        blocks.append(block)
        block = following[block]
    return blocks
    #: end
