def range_sum(prefix, low, high):
    """Returns the sum of the numbers from position `low` up to, not including, `high`.

    `prefix` contains the prefix sums of the numbers.
    """
    #: begin
    return prefix[high] - prefix[low]
    #: end
