def to_number(bits):
    """Returns the number for a list of bits, the last digit first."""
    #: begin
    number, value = 0, 1
    for bit in bits:
        number += bit * value
        value *= 2
    return number
    #: end
