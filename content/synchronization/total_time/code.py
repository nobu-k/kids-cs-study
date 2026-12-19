def total_time(phases: list[list[int]]) -> int:
    """Returns how long all phases take, with a barrier after each of them."""
    #: begin
    return sum(max(times) for times in phases)
    #: end
