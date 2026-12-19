def or_gate(a, b):
    """Returns 1 if at least one input is 1."""
    #: begin
    return nand(not_gate(a), not_gate(b))
    #: end
