def split_address(address: int, bits: int) -> tuple[int, int]:
    """Returns the page of an address, and the offset in this page."""
    #: begin
    size = 2**bits
    return address // size, address % size
    #: end
