def encrypt(message, key):
    """Encrypts or decrypts the bits of a message."""
    #: begin
    return [bit ^ other for bit, other in zip(message, key)]
    #: end
