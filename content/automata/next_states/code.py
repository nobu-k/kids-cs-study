def next_states(
    table: dict[tuple[str, str], list[str]], states: set[str], character: str
) -> set[str]:
    """Returns all states that the character leads to."""
    #: begin
    result = set()
    for state in states:
        result.update(table.get((state, character), []))
    return result
    #: end


def accepts_any(
    table: dict[tuple[str, str], list[str]], start: str, accepting: str, text: str
) -> bool:
    """Returns whether one of the possible ways ends in the accepting state."""
    states = {start}
    for character in text:
        states = next_states(table, states, character)
    return accepting in states
