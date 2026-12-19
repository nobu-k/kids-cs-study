def pack_number(number: int) -> list[int]:
    """Returns the bytes of a number, with as few bytes as necessary."""
    packed = []
    #: begin
    while number >= 128:
        packed.append(number % 128 + 128)
        number //= 128
    packed.append(number)
    #: end
    return packed
