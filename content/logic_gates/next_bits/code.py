def next_bits(stored: list[int], new: list[int], write: int) -> list[int]:
    """Returns the bits that a register stores in the next round."""
    #: begin
    return [choose(old, bit, write) for old, bit in zip(stored, new)]
    #: end
