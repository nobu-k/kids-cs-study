def add_three(a: int, b: int, carry: int) -> tuple[int, int]:
    """Returns the digit and the new carry of a + b + carry."""
    #: begin
    digit, first = add_bits(a, b)
    digit, second = add_bits(digit, carry)
    return digit, or_gate(first, second)
    #: end
