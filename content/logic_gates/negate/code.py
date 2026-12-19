def negate(bits: list[int]) -> list[int]:
    """Returns the bits that stand for the negative number."""
    #: begin
    turned = [not_gate(bit) for bit in bits]
    return add_numbers(turned, to_bits(1, len(bits)))
    #: end
