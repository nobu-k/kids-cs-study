def check_password(stored, password):
    """Returns whether the password belongs to the stored pair (salt, hash)."""
    #: begin
    salt, expected = stored
    return digest(salt + password) == expected
    #: end
