def serve(process: Process, call: Call, now: int, output: list[int]) -> None:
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
