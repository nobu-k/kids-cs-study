def run_slice(process, slice):
    """Runs a process until its time is over, or until it makes a system call."""
    #: begin
    for _ in range(slice):
        call = step(process)
        if call is not None:
            return call
    return None
    #: end
