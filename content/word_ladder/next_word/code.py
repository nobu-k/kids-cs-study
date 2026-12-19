def next_word(index: Index, steps: dict[str, int], word: str) -> str | None:
    """Returns a neighbor of `word` that is one step closer to the goal.

    `steps` has the number of steps to the goal for each word. Returns None if `word`
    is the goal.
    """
    #: begin
    for neighbor in neighbors(index, word):
        if steps[neighbor] < steps[word]:
            return neighbor
    return None
    #: end
