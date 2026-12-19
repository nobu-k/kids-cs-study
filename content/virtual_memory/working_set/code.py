def working_set(pages: list[int], window: int) -> int:
    """Returns how many different pages are used within a window, at most."""
    #: begin
    starts = range(max(len(pages) - window, 0) + 1)
    return max(len(set(pages[start : start + window])) for start in starts)
    #: end
