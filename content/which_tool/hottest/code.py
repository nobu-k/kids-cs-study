def hottest(temperatures: list[int], days: int) -> list[int]:
    """Returns the highest temperature of each period of `days` days in a row."""
    #: begin
    # The positions of days that can still become the hottest one. They get colder and colder.
    candidates = deque()
    result = []
    for day, temperature in enumerate(temperatures):
        while candidates and temperatures[candidates[-1]] <= temperature:
            candidates.pop()
        candidates.append(day)
        if candidates[0] == day - days:
            candidates.popleft()
        if day >= days - 1:
            result.append(temperatures[candidates[0]])
    return result
    #: end
