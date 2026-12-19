def check_password(stored: tuple[str, int], password: str) -> bool:
    """Returns whether the password belongs to the stored pair (salt, hash)."""
    #: begin
    salt, expected = stored
    return digest(salt + password) == expected
    #: end
