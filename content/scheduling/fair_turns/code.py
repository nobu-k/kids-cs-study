def fair_turns(weights: list[int], count: int) -> list[int]:
    """Returns the tasks of the next turns. Each weight divides 12."""
    used = [0] * len(weights)
    turns = []
    for _ in range(count):
        #: bug
        task = 0
        #: begin
        task = used.index(min(used))
        used[task] += 12 // weights[task]
        #: end
        turns.append(task)
    return turns
