def find_ladder(words, start, goal):
    """Returns the words of a shortest ladder from `start` to `goal`, or None."""
    #: begin
    index = build_index(words)
    steps = steps_to(index, goal)
    if start not in steps:
        return None
    word = start
    ladder = [word]
    while word != goal:
        for neighbor in neighbors(index, word):
            if steps[neighbor] < steps[word]:
                word = neighbor
                break
        ladder.append(word)
    return ladder
    #: end
