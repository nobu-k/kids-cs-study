def _hash(self, key: str) -> int:
    """Turns `key` into a number from 0 to 2**64 - 1."""
    #: begin
    result = 0
    for byte in key.encode():
        result = (result * 31 + byte) % 2**64
    return result
    #: end
