def fingerprint(text: str) -> int:
    """Returns a number that depends on every character. (Only a toy!)"""
    number = 14695981039346656037
    for byte in text.encode():
        number = (number ^ byte) * 1099511628211 % 2**64
        number ^= number >> 29
    return number


def find_password(stolen: int, words: list[str]) -> str | None:
    """Returns the word with this fingerprint, or None."""
    #: begin
    for word in words:
        if fingerprint(word) == stolen:
            return word
    return None
    #: end
