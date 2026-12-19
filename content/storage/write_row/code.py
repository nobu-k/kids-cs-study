def write_row(number, name):
    """Returns the bytes of a row, as a list of numbers from 0 to 255."""
    #: begin
    text = name.encode()
    return [*number.to_bytes(4, "big"), len(text), *text]
    #: end
