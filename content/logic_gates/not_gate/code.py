def not_gate(a: int) -> int:
    """Returns the opposite of `a`."""
    #: begin
    return nand(a, a)
    #: end
