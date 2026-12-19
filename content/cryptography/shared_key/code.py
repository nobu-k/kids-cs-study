P = 2147483647
G = 7


def public_number(secret: int) -> int:
    """Returns the number that everybody may know."""
    return power_mod(G, secret, P)


def shared_key(received: int, secret: int) -> int:
    """Returns the key that both know in the end."""
    #: begin
    return power_mod(received, secret, P)
    #: end
