def is_stuck(waits_for: dict[int, int], program: int) -> bool:
    """Returns whether `program` waits for a deadlock."""
    #: begin
    visited = set()
    while program in waits_for:
        if program in visited:
            return True
        visited.add(program)
        program = waits_for[program]
    return False
    #: end
