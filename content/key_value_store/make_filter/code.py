def make_filter(keys, size):
    """Returns the bits of a Bloom filter for the keys."""
    bits = [False] * size
    #: begin
    for key in keys:
        for position in positions_of(key, size):
            bits[position] = True
    #: end
    return bits
