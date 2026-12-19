def xor_gate(a, b):
    """Returns 1 if exactly one input is 1."""
    #: begin
    return and_gate(or_gate(a, b), nand(a, b))
    #: end
