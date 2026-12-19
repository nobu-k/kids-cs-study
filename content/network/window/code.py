def window(confirmed: list[int], size: int, count: int) -> list[int]:
    """Returns the packets that may be on their way now."""
    #: begin
    start = 0
    while start in confirmed:
        start += 1
    end = min(start + size, count)
    return [number for number in range(start, end) if number not in confirmed]
    #: end
