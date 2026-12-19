def next_task(tasks: list[tuple[int, int]]) -> int:
    """Returns the index of the task that should run next."""
    #: begin
    values = [priority + waiting // 10 for priority, waiting in tasks]
    return values.index(max(values))
    #: end
