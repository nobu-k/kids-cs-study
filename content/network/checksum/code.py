def checksum(message):
    """Returns the sum of the bytes, as a single byte."""
    #: begin
    return sum(message) % 256
    #: end
