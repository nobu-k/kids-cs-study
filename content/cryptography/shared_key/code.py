P = 2147483647
G = 7


def public_number(secret):
    """Returns the number that everybody may know."""
    return power_mod(G, secret, P)


def shared_key(received, secret):
    """Returns the key that both know in the end."""
    #: begin
    return power_mod(received, secret, P)
    #: end
