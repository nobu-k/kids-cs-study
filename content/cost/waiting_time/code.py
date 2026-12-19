def waiting_time(seconds_for_1000: float, seconds_for_2000: float, photos: int) -> float:
    """Returns how many seconds the program needs for `photos` photos."""
    #: begin
    factor = seconds_for_2000 / seconds_for_1000
    size = 1000
    seconds = seconds_for_1000
    while size < photos:
        size = size * 2
        seconds = seconds * factor
    return seconds
    #: end
