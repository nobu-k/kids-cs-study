def may_contain(bits: list[bool], key: str) -> bool:
    """Returns whether the key may have been added to the filter."""
    #: begin
    return all(bits[position] for position in positions_of(key, len(bits)))
    #: end
