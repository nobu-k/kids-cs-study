def power(base: int, exponent: int) -> int:
    """Returns base to the power of exponent, which is not negative."""
    #: begin
    if exponent == 0:
        return 1
    half = power(base, exponent // 2)
    result = half * half
    if exponent % 2 == 1:
        result *= base
    return result
    #: end
