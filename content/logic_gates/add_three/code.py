def add_three(a, b, carry):
    """Returns the digit and the new carry of a + b + carry."""
    #: begin
    digit, first = add_bits(a, b)
    digit, second = add_bits(digit, carry)
    return digit, or_gate(first, second)
    #: end
