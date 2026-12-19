def guess_shift(secret: str) -> int:
    """Returns the shift that was probably used for this English text."""
    #: begin
    alphabet = "abcdefghijklmnopqrstuvwxyz"
    most_frequent = max(alphabet, key=secret.count)
    return (ord(most_frequent) - ord("e")) % 26
    #: end
