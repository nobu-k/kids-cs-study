def rooms_needed(meetings: list[tuple[int, int]]) -> int:
    """Returns how many rooms are necessary for the meetings, pairs of start and end."""
    #: begin
    # When the meetings in the rooms end.
    ends = []
    for start, end in sorted(meetings):
        if ends and ends[0] <= start:
            heapq.heapreplace(ends, end)
        else:
            heapq.heappush(ends, end)
    return len(ends)
    #: end
