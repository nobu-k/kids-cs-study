def gcd_program() -> str:
    """Returns a program that prints the greatest common divisor of a and b."""
    #: begin
    return """
    while b > 0 {
        rest = a % b
        a = b
        b = rest
    }
    print a
    """
    #: end
