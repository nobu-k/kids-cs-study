def to_bits(number: int, count: int) -> list[int]:
    """Returns `count` bits of `number`, the last digit first."""
    #: begin
    bits = []
    for _ in range(count):
        bits.append(number % 2)
        number //= 2
    return bits
    #: end
