def next_bits(stored, new, write):
    """Returns the bits that a register stores in the next round."""
    #: begin
    return [choose(old, bit, write) for old, bit in zip(stored, new)]
    #: end
