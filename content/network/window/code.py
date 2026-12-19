def window(confirmed, size, count):
    """Returns the packets that may be on their way now."""
    #: begin
    start = 0
    while start in confirmed:
        start += 1
    end = min(start + size, count)
    return [number for number in range(start, end) if number not in confirmed]
    #: end
