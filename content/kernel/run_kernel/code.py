def run_kernel(processes: list[Process]) -> list[int]:
    """Runs all processes until they have ended. Returns what they have printed."""
    output = []
    now = 0
    last = len(processes) - 1
    while any(process.state != "ended" for process in processes) and now < 1000:
        wake_up(processes, now)
        #: begin
        index = choose(processes, last)
        if index is not None:
            last = index
            call = run_slice(processes[index], 4)
            if call is not None:
                serve(processes[index], call, now, output)
        #: end
        now += 1
    return output
