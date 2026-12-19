def count_halvings(n: int) -> int:
    """Returns how many times n can be halved, rounding down, until it is 1."""
    #: begin
    count = 0
    while n > 1:
        n = n // 2
        count += 1
    return count
    #: end
