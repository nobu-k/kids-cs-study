def step(process: Process) -> Call | None:
    """Executes one instruction. Returns a system call as a pair, or None."""
    instruction = process.program[process.position]
    #: begin
    process.position += 1
    match instruction:
        case ("add", number):
            process.value += number
        case ("jump", target):
            if process.value != 0:
                process.position = target
        case ("call", name, number):
            return name, number
    return None
    #: end
