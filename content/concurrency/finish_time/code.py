def finish_time(tasks, workers):
    """Returns when all tasks are done, if each free worker takes the next one."""
    #: begin
    busy_until = [0] * workers
    for task in tasks:
        worker = busy_until.index(min(busy_until))
        busy_until[worker] += task
    return max(busy_until)
    #: end
