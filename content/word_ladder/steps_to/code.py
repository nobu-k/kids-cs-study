def steps_to(index: Index, goal: str) -> dict[str, int]:
    """Returns a dict with the number of steps from each word to `goal`.

    Words from which the goal cannot be reached are missing.
    """
    #: begin
    steps = {goal: 0}
    queue = deque([goal])
    while queue:
        word = queue.popleft()
        for neighbor in neighbors(index, word):
            if neighbor not in steps:
                steps[neighbor] = steps[word] + 1
                queue.append(neighbor)
    return steps
    #: end
