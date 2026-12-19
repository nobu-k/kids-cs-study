def gcd(a: int, b: int) -> int:
    """Returns the largest number that divides both `a` and `b`."""
    #: bug
    while b != 0:
        a = b
        b = a % b
    return a
    #: begin
    while b != 0:
        a, b = b, a % b
    return a
    #: end
