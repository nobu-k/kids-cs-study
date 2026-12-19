def paused_periods(work: list[int], quota: int) -> int:
    """Returns in how many periods there was more to do than allowed."""
    left = 0
    paused = 0
    #: begin
    for new in work:
        left += new
        if left > quota:
            paused += 1
        left = max(left - quota, 0)
    #: end
    return paused
