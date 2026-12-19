def add_numbers(a: list[int], b: list[int]) -> list[int]:
    """Returns the bits of the sum of two numbers with the same number of bits."""
    #: begin
    result = []
    carry = 0
    for bit_a, bit_b in zip(a, b):
        digit, carry = add_three(bit_a, bit_b, carry)
        result.append(digit)
    return result
    #: end
