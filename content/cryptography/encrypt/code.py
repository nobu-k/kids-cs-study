def encrypt(message: list[int], key: list[int]) -> list[int]:
    """Encrypts or decrypts the bits of a message."""
    #: begin
    return [bit ^ other for bit, other in zip(message, key)]
    #: end
