def add_bits(a: int, b: int) -> tuple[int, int]:
    """Returns the digit and the carry of a + b."""
    #: begin
    return xor_gate(a, b), and_gate(a, b)
    #: end
