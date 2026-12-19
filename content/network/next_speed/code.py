def next_speed(speed: int, lost: bool) -> int:
    """Returns the number of packets to send in the next round."""
    #: begin
    return max(speed // 2, 1) if lost else speed + 1
    #: end
