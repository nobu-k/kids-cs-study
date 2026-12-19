def power_mod(base: int, exponent: int, modulus: int) -> int:
    """Returns the remainder of base^exponent divided by modulus."""
    #: begin
    result = 1
    while exponent > 0:
        if exponent % 2 == 1:
            result = result * base % modulus
        base = base * base % modulus
        exponent //= 2
    return result
    #: end
