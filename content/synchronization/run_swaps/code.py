def run_swaps(turns: list[int]) -> tuple[int, int]:
    """Returns the counter, and how many swaps have failed."""
    counter = 0
    failures = 0
    seen = {}
    #: begin
    for thread in turns:
        if thread not in seen:
            seen[thread] = counter
        elif seen.pop(thread) == counter:
            counter += 1
        else:
            failures += 1
    #: end
    return counter, failures
