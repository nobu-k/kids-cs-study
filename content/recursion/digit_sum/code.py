def digit_sum(n: int) -> int:
    """Returns the sum of the digits of n, which is not negative."""
    #: begin
    if n < 10:
        return n
    return digit_sum(n // 10) + n % 10
    #: end
