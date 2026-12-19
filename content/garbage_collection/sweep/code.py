def sweep(memory: Memory, roots: list[int]) -> int:
    """Removes all objects that cannot be reached. Returns their number."""
    #: begin
    marked = mark(memory, roots)
    garbage = [number for number in memory if number not in marked]
    for number in garbage:
        del memory[number]
    return len(garbage)
    #: end
