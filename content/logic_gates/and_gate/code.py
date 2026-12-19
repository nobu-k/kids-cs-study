def and_gate(a, b):
    """Returns 1 if both inputs are 1."""
    #: begin
    return not_gate(nand(a, b))
    #: end
