def finish_times(durations: list[int]) -> list[int]:
    """Returns when each program has finished if they run one after the other."""
    #: begin
    time = 0
    result = []
    for duration in durations:
        time += duration
        result.append(time)
    return result
    #: end
