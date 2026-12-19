def round_robin(durations: list[int], slice: int) -> list[int]:
    """Returns which program runs in each unit of time, if they take turns."""
    queue = deque(range(len(durations)))
    left = list(durations)
    schedule = []
    #: begin
    while queue:
        program = queue.popleft()
        time = min(slice, left[program])
        schedule += [program] * time
        left[program] -= time
        if left[program] > 0:
            queue.append(program)
    #: end
    return schedule
