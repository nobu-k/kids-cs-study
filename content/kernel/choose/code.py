def choose(processes: list[Process], last: int) -> int | None:
    """Returns the index of the next ready process after `last`, or None."""
    #: begin
    for distance in range(1, len(processes) + 1):
        index = (last + distance) % len(processes)
        if processes[index].state == "ready":
            return index
    return None
    #: end
