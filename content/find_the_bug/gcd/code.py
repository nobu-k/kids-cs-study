def gcd(a, b):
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
