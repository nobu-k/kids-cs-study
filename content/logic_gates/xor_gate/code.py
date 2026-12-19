def xor_gate(a: int, b: int) -> int:
    """Returns 1 if exactly one input is 1."""
    #: begin
    return and_gate(or_gate(a, b), nand(a, b))
    #: end
