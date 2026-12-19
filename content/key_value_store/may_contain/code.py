def may_contain(bits, key):
    """Returns whether the key may have been added to the filter."""
    #: begin
    return all(bits[position] for position in positions_of(key, len(bits)))
    #: end
