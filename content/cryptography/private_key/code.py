E = 17


def private_key(p: int, q: int) -> int:
    """Returns the private number d for the primes p and q."""
    #: begin
    m = (p - 1) * (q - 1)
    d = 1
    while E * d % m != 1:
        d += 1
    return d
    #: end
