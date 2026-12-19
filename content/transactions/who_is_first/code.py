def who_is_first(steps: list[Step]) -> list[tuple[int, int]]:
    """Returns the pairs (a, b): a step of a comes before a conflicting one of b."""
    pairs = set()
    #: begin
    for i, first in enumerate(steps):
        for second in steps[i + 1 :]:
            if conflict(first, second):
                pairs.add((first[0], second[0]))
    #: end
    return sorted(pairs)
