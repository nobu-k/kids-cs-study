def split_address(address, bits):
    """Returns the page of an address, and the offset in this page."""
    #: begin
    size = 2**bits
    return address // size, address % size
    #: end
