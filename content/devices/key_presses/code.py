def key_presses(times: list[int], quiet: int) -> list[int]:
    """Returns the times of the signals that are real presses."""
    #: begin
    presses = []
    for time in times:
        if not presses or time - presses[-1] >= quiet:
            presses.append(time)
    return presses
    #: end
