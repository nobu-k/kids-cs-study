def load(lines: list[str]) -> dict[str, str]:
    """Returns the keys and values after all lines of the log."""
    memory = {}
    #: begin
    for line in lines:
        command, key, *value = line.split()
        if command == "set":
            memory[key] = value[0]
        else:
            memory.pop(key, None)
    #: end
    return memory
