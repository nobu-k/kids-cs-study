def wake_up(processes: list[Process], now: int) -> None:
    """Makes all processes ready that have slept long enough."""
    #: begin
    for process in processes:
        if process.state == "sleeping" and process.wake_at <= now:
            process.state = "ready"
    #: end
