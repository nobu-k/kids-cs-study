def visits_in_last_hour(times: list[int]) -> list[int]:
    """Returns for each visit how many there were less than 60 minutes ago, with itself."""
    #: begin
    recent = deque()
    counts = []
    for now in times:
        recent.append(now)
        while now - recent[0] >= 60:
            recent.popleft()
        counts.append(len(recent))
    return counts
    #: end
