def find_block(direct: list[int], indirect: list[int], index: int) -> int | None:
    """Returns where the block with this index of a file is stored."""
    #: begin
    if index < len(direct):
        return direct[index]
    index -= len(direct)
    if index < len(indirect):
        return indirect[index]
    return None
    #: end
