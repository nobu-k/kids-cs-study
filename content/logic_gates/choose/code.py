def choose(a, b, select):
    """Returns `a` if `select` is 0, and `b` if it is 1."""
    #: begin
    return or_gate(and_gate(a, not_gate(select)), and_gate(b, select))
    #: end
