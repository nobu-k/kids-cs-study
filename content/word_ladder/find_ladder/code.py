def find_ladder(words: list[str], start: str, goal: str) -> list[str] | None:
    """Returns the words of a shortest ladder from `start` to `goal`, or None."""
    #: begin
    index = build_index(words)
    steps = steps_to(index, goal)
    if start not in steps:
        return None
    ladder = [start]
    while ladder[-1] != goal:
        ladder.append(next_word(index, steps, ladder[-1]))
    return ladder
    #: end
