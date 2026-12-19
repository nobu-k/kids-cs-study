def medians(numbers: list[int]) -> list[int]:
    """Returns the median after each of the numbers."""
    #: begin
    # The numbers in `lower` are negative, so that the largest one is on top.
    lower, upper = [], []
    result = []
    for number in numbers:
        heapq.heappush(lower, -number)
        heapq.heappush(upper, -heapq.heappop(lower))
        if len(upper) > len(lower):
            heapq.heappush(lower, -heapq.heappop(upper))
        result.append(-lower[0])
    return result
    #: end
