def run_order(order: list[int]) -> int:
    """Returns the counter after both threads have done their steps in this order."""
    counter = 0
    register = [0, 0]
    position = [0, 0]
    for thread in order:
        step = STEPS[position[thread]]
        position[thread] += 1
        #: begin
        if step == "read":
            register[thread] = counter
        elif step == "add":
            register[thread] += 1
        else:
            counter = register[thread]
        #: end
    return counter
