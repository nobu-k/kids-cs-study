def serve(process, call, now, output):
    """Does what a process has asked for."""
    name, number = call
    #: begin
    if name == "print":
        output.append(process.value)
    elif name == "sleep":
        process.state = "sleeping"
        process.wake_at = now + number
    else:
        process.state = "ended"
    #: end
