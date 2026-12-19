def missed(tasks: list[tuple[int, int]]) -> int:
    """Returns how many tasks (time, deadline) finish too late."""
    #: begin
    now = 0
    count = 0
    for time, deadline in sorted(tasks, key=lambda task: task[1]):
        now += time
        if now > deadline:
            count += 1
    return count
    #: end
