def checksum(message: bytes) -> int:
    """Returns the sum of the bytes, as a single byte."""
    #: begin
    return sum(message) % 256
    #: end
