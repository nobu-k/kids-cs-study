# "lock" or "unlock", and the number of the lock.
type Step = tuple[str, int]


def try_step(locks: list[Lock], thread: int, step: Step) -> bool:
    """Executes ("lock", n) or ("unlock", n). Returns False if the thread has to wait."""
    name, number = step
    if name == "lock":
        return locks[number].try_lock(thread)
    locks[number].unlock(thread)
    return True


def has_deadlock(programs: list[list[Step]], order: list[int]) -> bool:
    """Returns whether the threads block each other. The order is repeated."""
    locks = [Lock(), Lock()]
    left = [list(program) for program in programs]
    #: begin
    while any(left):
        moved = False
        for thread in order:
            if left[thread] and try_step(locks, thread, left[thread][0]):
                left[thread].pop(0)
                moved = True
        if not moved:
            return True
    return False
    #: end
