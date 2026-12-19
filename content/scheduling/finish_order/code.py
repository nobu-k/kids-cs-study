def finish_order(times: list[int]) -> list[int]:
    """Returns the numbers of the tasks in the order in which they finish."""
    levels = [list(enumerate(times)), [], []]
    finished = []
    #: begin
    while any(levels):
        level = next(i for i in range(3) if levels[i])
        task, time = levels[level].pop(0)
        time -= 2**level
        if time <= 0:
            finished.append(task)
        else:
            levels[min(level + 1, 2)].append((task, time))
    #: end
    return finished
