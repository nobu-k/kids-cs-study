LOCKED_STEPS = ["lock", "read", "add", "write", "unlock"]


def run_locked(order: list[int]) -> int:
    """Returns the counter after two threads with a lock have finished."""
    lock = Lock()
    counter = 0
    register = [0, 0]
    position = [0, 0]
    while position != [5, 5]:
        for thread in order:
            if position[thread] == 5:
                continue
            step = LOCKED_STEPS[position[thread]]
            #: begin
            if step == "lock" and not lock.try_lock(thread):
                continue
            if step == "unlock":
                lock.unlock(thread)
            #: end
            if step == "read":
                register[thread] = counter
            elif step == "write":
                counter = register[thread] + 1
            position[thread] += 1
    return counter
