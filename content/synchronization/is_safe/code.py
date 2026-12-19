def is_safe(free: int, programs: list[tuple[int, int]]) -> bool:
    """Returns whether all programs (holds, needs) can finish in some order."""
    programs = list(programs)
    #: begin
    while programs:
        possible = [program for program in programs if program[1] <= free]
        if not possible:
            return False
        programs.remove(possible[0])
        free += possible[0][0]
    #: end
    return True
