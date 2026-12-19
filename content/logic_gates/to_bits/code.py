def to_bits(number, count):
    """Returns `count` bits of `number`, the last digit first."""
    #: begin
    bits = []
    for _ in range(count):
        bits.append(number % 2)
        number //= 2
    return bits
    #: end
