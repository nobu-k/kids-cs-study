def range_sum(prefix: list[int], low: int, high: int) -> int:
    """Returns the sum of the numbers from position `low` up to, not including, `high`.

    `prefix` contains the prefix sums of the numbers.
    """
    #: begin
    return prefix[high] - prefix[low]
    #: end
