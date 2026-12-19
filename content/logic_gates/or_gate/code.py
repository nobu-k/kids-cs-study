def or_gate(a: int, b: int) -> int:
    """Returns 1 if at least one input is 1."""
    #: begin
    return nand(not_gate(a), not_gate(b))
    #: end
